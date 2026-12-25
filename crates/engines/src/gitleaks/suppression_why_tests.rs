// codechi:test zut
use super::suppression_why;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn suppression_why_cases() {
    let chain = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"b.toml\"\n")
        .with_file("/r/f/b.toml", "[extend]\npath = \"c.toml\"\n")
        .with_file("/r/f/c.toml", "[extend]\npath = \"d.toml\"\n")
        .with_file("/r/f/d.toml", "[allowlist]\npaths = [\"x\"]\n");
    let config_and_ignore = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[allowlist]\npaths = [\"x\"]\n")
        .with_file("/r/f/.gitleaksignore", "config.py:aws-access-token:1\n");
    for (label, files, expected) in [
        (
            "allowlist in the fourth config",
            chain,
            "gitleaks config `d.toml` declares an allowlist (`allowlist`); the rule file is the only home for an exception, so cctao reads no findings under it",
        ),
        (
            "config refusal before ignore entries",
            config_and_ignore,
            "gitleaks config `.gitleaks.toml` declares an allowlist (`allowlist`); the rule file is the only home for an exception, so cctao reads no findings under it",
        ),
    ] {
        assert_eq!(suppression_why(Path::new("/r/f"), None, &files), Some(expected.to_string()), "{label}");
    }
}

#[test]
fn suppression_why_refuses_an_unreadable_chain_member() {
    let files = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"b.toml\"\n")
        .with_file("/r/f/b.toml", "title = \"b\"\n")
        .with_failing_call(FilesOp::ReadBytes, 2, FileError::Other("permission denied".into()));
    assert_eq!(
        suppression_why(Path::new("/r/f"), None, &files),
        Some("gitleaks config `b.toml` cannot be read (permission denied), so cctao cannot tell whether it declares an allowlist and reads no findings under it".to_string())
    );
}

#[test]
fn suppression_why_refuses_an_unreadable_folder_config() {
    let files = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "title = \"f\"\n")
        .with_failing_call(FilesOp::ReadBytes, 1, FileError::Other("permission denied".into()));
    assert_eq!(
        suppression_why(Path::new("/r/f"), None, &files),
        Some("gitleaks config `.gitleaks.toml` cannot be read (permission denied), so cctao cannot tell whether it declares an allowlist and reads no findings under it".to_string())
    );
}

#[test]
fn suppression_why_refuses_a_non_utf8_chain_member() {
    let files = FakeFiles::new()
        .with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"b.toml\"\n")
        .with_file("/r/f/b.toml", b"# \xff\n");
    assert_eq!(
        suppression_why(Path::new("/r/f"), None, &files),
        Some("gitleaks config `b.toml` cannot be read (not UTF-8 text), so cctao cannot tell whether it declares an allowlist and reads no findings under it".into())
    );
}

#[test]
fn suppression_why_refuses_an_unreadable_ignore_file() {
    for (label, files, error) in [
        (
            "read fails",
            FakeFiles::new()
                .with_file("/r/f/.gitleaksignore", "x:y:1\n")
                .with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into())),
            "permission denied",
        ),
        ("not UTF-8", FakeFiles::new().with_file("/r/f/.gitleaksignore", [0xff, 0xfe, b'x']), "not UTF-8 text"),
        ("pipe", FakeFiles::new().with_fifo("/r/f/.gitleaksignore"), "not a regular file"),
    ] {
        assert_eq!(
            suppression_why(Path::new("/r/f"), None, &files),
            Some(format!("`.gitleaksignore` in the rule's folder cannot be read ({error}), so cctao cannot tell whether it lists findings to ignore and reads no findings under it")),
            "{label}"
        );
    }
}

#[test]
fn suppression_why_ignores_an_ignore_file_gitleaks_skips() {
    let path = "/r/f/.gitleaksignore";
    for (label, files) in [
        ("absent", FakeFiles::new()),
        ("folder", FakeFiles::new().with_folder(path)),
        ("dangling link", FakeFiles::new().with_link(path, "missing")),
    ] {
        assert_eq!(suppression_why(Path::new("/r/f"), None, &files), None, "{label}");
    }
}

#[test]
fn suppression_why_ignores_an_absent_chain_member() {
    let files = FakeFiles::new().with_file("/r/f/.gitleaks.toml", "[extend]\npath = \"b.toml\"\n");
    assert_eq!(suppression_why(Path::new("/r/f"), None, &files), None);
}
