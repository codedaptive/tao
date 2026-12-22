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
        .with_folder(top.join("plain"));
    let rows: &[(&[&str], bool)] = &[
        (&[], false),
        (&["sub", "inside.txt"], false),
        (&["plain", "configured"], true),
        (&["ignored"], true),
        (&["plain"], false),
    ];
    for &(paths, expected) in rows {
        let only: Vec<RelPath> = paths.iter().map(|path| RelPath::new(path)).collect();
        assert_eq!(settings_held(top, &only, &files), expected, "{paths:?}");
    }
}
