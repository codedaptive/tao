// codechi:test zut
use super::cargo_metadata_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

#[test]
fn cargo_metadata_reads_nested_unreadable_manifest_two_deep() {
    let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"cargo-metadata\"\ncheck = \"layers\"\nfix = \"f\"\n";
    let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"),
        top: Path::new("/repo"),
        files: &[RelPath::new("sub/deep/Cargo.toml")],
        fs: &FakeFiles::new().with_file("/repo/pkg/sub/deep/Cargo.toml", b"\xff\xfe"),
        env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
    };
    let expected = if cfg!(windows) {
        "/repo/pkg\\sub\\deep\\Cargo.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/sub/deep/Cargo.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(cargo_metadata_reads(rule, &at), Err(expected.to_string()));
}

#[test]
fn cargo_metadata_reads_cases() {
    let manifest = [RelPath::new("Cargo.toml")];
    let rows: &[(&str, &[RelPath], &[&str], &[&str])] = &[
        ("", &[], &["/repo/pkg/Cargo.toml", "/repo/.cargo/config"], &["/repo/.cargo/config"]),
        (
            "CARGO_HOME", &manifest, &["/repo/pkg/Cargo.toml", "/repo/Cargo.toml", "/repo/.cargo/config", "/repo/.cargo/config.toml", "/other/config.toml"],
            &["/repo/.cargo/config", "/other/config.toml", "/repo/pkg/Cargo.toml", "/repo/Cargo.toml"],
        ),
        (
            "", &manifest, &["/home/.cargo/config", "/repo/pkg/Cargo.toml"],
            &["/home/.cargo/config", "/repo/pkg/Cargo.toml"],
        ),
    ];
    for &(variable, files, present, want) in rows {
        let text = "version = 1\n[[rule]]\nid = \"a\"\nengine = \"cargo-metadata\"\ncheck = \"layers\"\nfix = \"f\"\n";
        let rule = &RuleFile::parse(text, Path::new(".")).unwrap().rules[0];
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files,
            fs: &present.iter().fold(FakeFiles::new(), |fs, &path| {
                fs.with_file(path, if path == "/repo/Cargo.toml" { "[workspace]" } else { "" })
            }),
            env: &|key| match key {
                crate::HOME_VAR => Some("/home".into()),
                _ if key == variable => Some("/other".into()),
                _ => None,
            },
        };
        assert_eq!(cargo_metadata_reads(rule, &at), Ok(want.iter().map(PathBuf::from).collect::<Vec<_>>()), "{present:?}");
    }
}
