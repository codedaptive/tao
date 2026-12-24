// codechi:test zut
use super::config_held;
use crate::fake_top::FAKE_TOP;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn config_held_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new()
        .with_file(top.join("file/.gitleaks.toml"), b"")
        .with_folder(top.join("folder/.gitleaks.toml"))
        .with_folder(top.join("absent"))
        .with_link(top.join("file-link/.gitleaks.toml"), "../file/.gitleaks.toml")
        .with_link(top.join("folder-link/.gitleaks.toml"), "../absent")
        .with_link(top.join("dangling/.gitleaks.toml"), "missing")
        .with_unreadable_folder(top.join("locked"))
        .with_file(top.join("notes.txt"), b"x");
    let mut failures = Vec::new();
    for (dir, expected) in [
        ("file", true),
        ("folder", true),
        ("file-link", true),
        ("folder-link", true),
        ("dangling", false),
        ("absent", false),
        ("locked", true),
        ("notes.txt", false),
    ] {
        let actual = config_held(&top.join(dir), &files);
        if actual != expected {
            failures.push((dir, expected, actual));
        }
    }
    assert!(failures.is_empty(), "(dir, expected, actual): {failures:?}");
    let io_error = FakeFiles::new()
        .with_file(top.join("io/.gitleaks.toml"), b"")
        .with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("disk error".into()));
    assert!(config_held(&top.join("io"), &io_error), "an I/O error on the look counts as held");
}
