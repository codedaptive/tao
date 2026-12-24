// codechi:test zut
use super::settings_held;
use crate::fake_top::FAKE_TOP;
use ports_fakes::FakeFiles;
use rules::RelPath;
use std::path::Path;

#[test]
fn settings_held_cases() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new()
        .with_file(top.join("configured/.gitleaks.toml"), b"")
        .with_file(top.join("ignored/.gitleaksignore"), b"")
        .with_folder(top.join("directory/.gitleaks.toml"))
        .with_folder(top.join("ignore-dir/.gitleaksignore"))
        .with_folder(top.join("plain"))
        .with_file(top.join("notes.txt"), b"x")
        .with_fifo(top.join("pipe/.gitleaksignore"))
        .with_unreadable_folder(top.join("locked"))
        .with_link(top.join("config-file-link/.gitleaks.toml"), "../configured/.gitleaks.toml")
        .with_link(top.join("config-dir-link/.gitleaks.toml"), "../plain")
        .with_link(top.join("config-dangling/.gitleaks.toml"), "missing")
        .with_link(top.join("ignore-file-link/.gitleaksignore"), "../ignored/.gitleaksignore")
        .with_link(top.join("ignore-dir-link/.gitleaksignore"), "../plain")
        .with_link(top.join("ignore-dangling/.gitleaksignore"), "missing");
    let rows: &[(&[&str], bool)] = &[
        (&[], false),
        (&["sub", "inside.txt"], false),
        (&["plain", "configured"], true),
        (&["plain"], false),
        (&["notes.txt"], false),
        (&["pipe"], true),
        (&["locked"], true),
        (&["configured"], true),
        (&["directory"], true),
        (&["config-file-link"], true),
        (&["config-dir-link"], true),
        (&["config-dangling"], false),
        (&["ignored"], true),
        (&["ignore-dir"], false),
        (&["ignore-file-link"], true),
        (&["ignore-dir-link"], false),
        (&["ignore-dangling"], false),
    ];
    let mut failures = Vec::new();
    for &(paths, expected) in rows {
        let only: Vec<RelPath> = paths.iter().map(|path| RelPath::new(path)).collect();
        let actual = settings_held(top, &only, &files);
        if actual != expected {
            failures.push((paths, expected, actual));
        }
    }
    assert!(failures.is_empty(), "(paths, expected, actual): {failures:?}");
}
