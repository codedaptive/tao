// codechi:test zut
use super::gitleaks_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, Rule};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[test]
fn gitleaks_reads_cases() {
    let extends = |next: &str| format!("[extend]\npath = \"{next}\"\n");
    let rows: [(&str, Option<&str>, Vec<(&str, String)>, Vec<&str>); 6] = [
        ("nested settings force a folder run", None, vec![("/r/f/sub/.gitleaks.toml", String::new()), ("/r/f/sub/.gitleaksignore", String::new())], vec![]),
        ("no config anywhere", None, vec![("/r/.gitleaks.toml", String::new())], vec![]),
        ("the folder's .gitleaks.toml", None, vec![("/r/f/.gitleaks.toml", String::new())], vec!["/r/f/.gitleaks.toml"]),
        (
            "every extended file, past the guard's three",
            None,
            vec![
                ("/r/f/.gitleaks.toml", extends("a.toml")),
                ("/r/f/a.toml", extends("b.toml")),
                ("/r/f/b.toml", extends("c.toml")),
                ("/r/f/c.toml", String::new()),
            ],
            vec!["/r/f/.gitleaks.toml", "/r/f/a.toml", "/r/f/b.toml", "/r/f/c.toml"],
        ),
        (
            "the rule's config replaces .gitleaks.toml",
            Some("lint/leaks.toml"),
            vec![("/r/f/.gitleaks.toml", String::new()), ("/r/f/lint/leaks.toml", String::new())],
            vec!["/r/f/lint/leaks.toml"],
        ),
        (
            "the folder's .gitleaksignore",
            None,
            vec![("/r/f/.gitleaksignore", "x:y:1\n".into())],
            vec!["/r/f/.gitleaksignore"],
        ),
    ];
    for (label, config, files, expected) in rows {
        let disk: HashMap<PathBuf, String> = files.into_iter().map(|(path, text)| (path.into(), text)).collect();
        let read = |path: &Path| disk.get(path).cloned();
        let env = |_: &str| None;
        let at = ReadsAt {
            files: &[], folder: Path::new("/r/f"), top: Path::new("/r"), read: &read,
            fs: &ports_fakes::FakeFiles::new(), env: &env,
        };
        let want: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Gitleaks, "x") };
        assert_eq!(gitleaks_reads(&rule, &at), want, "{label}");
    }
}
