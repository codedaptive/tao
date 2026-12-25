// codechi:test zut
use super::gitleaks_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

#[test]
fn gitleaks_reads_cases() {
    let extends = |next: &str| format!("[extend]\npath = \"{next}\"\n");
    let rows: [(&str, Option<&str>, Vec<(&str, String)>, Vec<&str>); 6] = [
        ("nested settings force a folder run", None, vec![("/r/f/sub/.gitleaks.toml", String::new()), ("/r/f/sub/.gitleaksignore", String::new())], vec![]),
        ("no config anywhere", None, vec![("/r/.gitleaks.toml", String::new())], vec![]),
        ("the folder's .gitleaks.toml", None, vec![("/r/f/.gitleaks.toml", String::new())], vec!["/r/f/.gitleaks.toml"]),
        (
            "every extended file, four configs deep",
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
        assert_eq!(gitleaks_reads(&rule, &at), Ok(want), "{label}");
    }
}

#[test]
fn gitleaks_reads_lists_what_it_cannot_read() {
    let chain = || FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[extend]\npath = 'b.toml'\n")
        .with_file("/r/f/c.toml", "");
    let rule = Rule::new("r", Engine::Gitleaks, "x");
    for (label, fs, expected) in [
        (
            "unreadable ignore file",
            FakeFiles::new().with_file("/r/f/.gitleaksignore", "x:y:1\n")
                .with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into())),
            Err("`.gitleaksignore` in the rule's folder cannot be read (permission denied), so cctao cannot tell whether it lists findings to ignore and reads no findings under it".into()),
        ),
        ("ignore folder", FakeFiles::new().with_folder("/r/f/.gitleaksignore"), Ok(vec![])),
        (
            "pipe ignore file",
            FakeFiles::new().with_fifo("/r/f/.gitleaksignore"),
            Err("`.gitleaksignore` in the rule's folder cannot be read (not a regular file), so cctao cannot tell whether it lists findings to ignore and reads no findings under it".into()),
        ),
        (
            "config folder",
            FakeFiles::new().with_folder("/r/f/.gitleaks.toml"),
            Err("gitleaks config `.gitleaks.toml` cannot be read (not a regular file), so cctao cannot tell whether it declares an allowlist and reads no findings under it".into()),
        ),
        (
            "unreadable chain member",
            chain().with_file("/r/f/b.toml", "[extend]\npath = 'c.toml'\n")
                .with_failing_call(FilesOp::ReadBytes, 2, FileError::Other("permission denied".into())),
            Err("gitleaks config `b.toml` cannot be read (permission denied), so cctao cannot tell whether it declares an allowlist and reads no findings under it".into()),
        ),
        (
            "non-UTF-8 chain member",
            chain().with_file("/r/f/b.toml", b"# \xff\n[extend]\npath = 'c.toml'\n"),
            Err("gitleaks config `b.toml` cannot be read (not UTF-8 text), so cctao cannot tell whether it declares an allowlist and reads no findings under it".into()),
        ),
        (
            "rejected config fails before the ignore file",
            FakeFiles::new().with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"bad.toml\"\n")
                .with_file("/r/f/bad.toml", "extend.path='next.toml'\n[allowlist]")
                .with_file("/r/f/next.toml", "")
                .with_file("/r/f/.gitleaksignore", "x:y:1\n"),
            Err("gitleaks config `bad.toml` declares an allowlist (`allowlist`); the rule file is the only home for an exception, so cctao reads no findings under it".into()),
        ),
    ] {
        let at = ReadsAt {
            files: &[], folder: Path::new("/r/f"), top: Path::new("/r"),
            fs: &fs, env: &|_: &str| None,
        };
        assert_eq!(gitleaks_reads(&rule, &at), expected, "{label}");
    }
}
