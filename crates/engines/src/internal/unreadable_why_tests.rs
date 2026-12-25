// codechi:test zut
use crate::unreadable_why::unreadable_why;
use ports::FileError;
use std::path::Path;

#[test]
fn unreadable_why_cases() {
    let mut failed = Vec::new();
    for (config, err, want) in [
        (
            ".swiftlint.yml",
            FileError::Other("permission denied".into()),
            ".swiftlint.yml: cctao cannot read it: permission denied; exceptions go in the rule file",
        ),
        (
            "ruff.toml",
            FileError::NotText,
            "ruff.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file",
        ),
    ] {
        let got = unreadable_why(Path::new(config), &err);
        if got != want {
            eprintln!("{config}: got {got}, expected {want}");
            failed.push(config);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
