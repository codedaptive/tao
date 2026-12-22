// codechi:test zut
use super::cargo_metadata_reads;
use crate::reads_at::ReadsAt;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn cargo_metadata_reads_cases() {
    let rows: &[(&str, &[&str], &[&str])] = &[
        (
            "CARGO_HOME", &["/repo/pkg/Cargo.toml", "/repo/Cargo.toml", "/repo/.cargo/config", "/repo/.cargo/config.toml", "/other/config.toml"],
            &["/repo/.cargo/config", "/other/config.toml", "/repo/pkg/Cargo.toml", "/repo/Cargo.toml"],
        ),
        (
            "", &["/home/.cargo/config", "/repo/pkg/Cargo.toml"],
            &["/home/.cargo/config", "/repo/pkg/Cargo.toml"],
        ),
    ];
    for &(variable, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"cargo-metadata\"\ncheck = \"layers\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new("Cargo.toml")],
            read: &|path| present.iter().any(|p| path == Path::new(p)).then(|| {
                if path == Path::new("/repo/Cargo.toml") { "[workspace]".into() } else { String::new() }
            }),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        assert_eq!(cargo_metadata_reads(rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
