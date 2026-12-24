// codechi:test zut
use super::gitleaks_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn gitleaks_reads_cases() {
    let extends = |next: &str| format!("[extend]\npath = \"{next}\"\n");
    let rows: [(&str, Option<&str>, Vec<(&str, String)>, Vec<&str>); 7] = [
        (
            "rejected config ends extensions but not the ignore file",
            None,
            vec![
                ("/r/f/.gitleaks.toml", extends("bad.toml")),
                ("/r/f/bad.toml", "extend.path='next.toml'\n[allowlist]".into()),
                ("/r/f/next.toml", String::new()),
                ("/r/f/.gitleaksignore", "x:y:1\n".into()),
            ],
            vec!["/r/f/.gitleaks.toml", "/r/f/bad.toml", "/r/f/.gitleaksignore"],
        ),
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
        let fs = files.into_iter().fold(FakeFiles::new(), |fs, (path, text)| fs.with_file(path, text));
        let env = |_: &str| None;
        let at = ReadsAt {
            files: &[], folder: Path::new("/r/f"), top: Path::new("/r"),
            fs: &fs, env: &env,
        };
        let want: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Gitleaks, "x") };
        assert_eq!(gitleaks_reads(&rule, &at), want, "{label}");
    }
}
