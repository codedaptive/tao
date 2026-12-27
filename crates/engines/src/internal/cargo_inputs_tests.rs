// codechi:test zut
use crate::cargo_inputs::cargo_inputs;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn cargo_inputs_workspace_root_separators() {
    let manifest = PathBuf::from("/repo/pkg/Cargo.toml");
    let mut failed = Vec::new();
    for (name, text, unreadable, windows_path) in [
        ("relative", "[package]\nworkspace = 'sub/ws'", "/repo/pkg/sub/ws/Cargo.toml", "/repo/pkg\\sub\\ws\\Cargo.toml"),
        ("absolute", "[package]\nworkspace = '/ws'", "/ws/Cargo.toml", "/ws\\Cargo.toml"),
    ] {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &FakeFiles::new().with_file(&manifest, text).with_file(unreadable, b"\xff\xfe"),
            env: &|_| None,
        };
        let path = if cfg!(windows) { windows_path } else { unreadable };
        let expected = Err(format!("{path}: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"));
        let got = cargo_inputs(&at, at.folder, std::slice::from_ref(&manifest));
        if got != expected {
            failed.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn cargo_inputs_cases() {
    let rows = [
        ("/repo/pkg/Cargo.toml", "[workspace]", None),
        ("/repo/pkg/Cargo.toml", "[package]", Some("/repo/Cargo.toml")),
        ("/repo/pkg/Cargo.toml", "[package]\nworkspace = 'other'", Some("/repo/pkg/other/Cargo.toml")),
        ("/repo/pkg/Cargo.toml", "[invalid", None),
        ("/repo/pkg/Cargo.toml", "[package]\nworkspace = 'unreadable'", None),
        ("/repo/ws/mid/pkg/Cargo.toml", "[package]", Some("/repo/ws/Cargo.toml")),
    ];
    for (manifest, text, workspace) in rows {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &FakeFiles::new()
                .with_file(manifest, text)
                .with_folder("/repo/pkg/unreadable/Cargo.toml")
                .with_file("/repo/ws/mid/Cargo.toml", "[package]")
                .with_file("/repo/ws/Cargo.toml", "[workspace]")
                .with_file("/repo/Cargo.toml", "[workspace]")
                .with_file("/repo/pkg/other/Cargo.toml", "[workspace]")
                .with_file("/repo/.cargo/config.toml", "")
                .with_file("/home/.cargo/config", ""),
            env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
        };
        let want = ["/repo/.cargo/config.toml", "/home/.cargo/config", manifest]
            .into_iter().chain(workspace).map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(cargo_inputs(&at, at.folder, &[PathBuf::from(manifest)]), Ok(want), "{manifest}: {text}");
    }
    let manifest = PathBuf::from("/repo/pkg/Cargo.toml");
    for (name, files) in [
        ("absent manifest", FakeFiles::new()),
        ("manifest is a folder", FakeFiles::new().with_folder(&manifest)),
    ] {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &files.with_file("/repo/.cargo/config.toml", "").with_file("/home/.cargo/config", ""),
            env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
        };
        let want = ["/repo/.cargo/config.toml", "/home/.cargo/config"].map(PathBuf::from).to_vec();
        assert_eq!(cargo_inputs(&at, at.folder, std::slice::from_ref(&manifest)), Ok(want), "{name}");
    }
    for (name, text, unreadable) in [
        ("unreadable manifest", "", "/repo/pkg/Cargo.toml"),
        ("unreadable config", "[workspace]", "/repo/.cargo/config.toml"),
        ("unreadable explicit workspace", "[package]\nworkspace = 'other'", "/repo/pkg/other/Cargo.toml"),
        ("unreadable parent manifest", "[package]", "/repo/Cargo.toml"),
    ] {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &FakeFiles::new().with_file(&manifest, text).with_file(unreadable, b"\xff\xfe"),
            env: &|_| None,
        };
        let got = cargo_inputs(&at, at.folder, std::slice::from_ref(&manifest)).map_err(|why| why.replace('\\', "/"));
        let why = format!("{unreadable}: cctao cannot read it: not UTF-8 text; exceptions go in the rule file");
        assert_eq!(got, Err(why), "{name}");
    }
    for (name, cargo_home, config) in [
        ("empty CARGO_HOME", "", "/repo/work/user/.cargo/config"),
        ("relative CARGO_HOME", "cache", "/repo/work/cache/config.toml"),
    ] {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &FakeFiles::new()
                .with_file("/repo/work/Cargo.toml", "[workspace]")
                .with_file("/repo/.cargo/config", "")
                .with_file("/repo/work/user/.cargo/config", "")
                .with_file("/repo/work/cache/config.toml", ""),
            env: &|key| match key {
                "CARGO_HOME" => Some(cargo_home.into()),
                crate::HOME_VAR => Some("user".into()),
                _ => None,
            },
        };
        let want = ["/repo/.cargo/config", config].map(PathBuf::from).to_vec();
        assert_eq!(cargo_inputs(&at, Path::new("/repo/work"), &[]), Ok(want), "{name}");
    }
}

#[test]
fn cargo_inputs_home_nested_unreadable() {
    let at = ReadsAt {
        folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
        fs: &FakeFiles::new().with_file("/repo/pkg/u/h/.cargo/config.toml", b"\xff\xfe"),
        env: &|key| (key == crate::HOME_VAR).then(|| "u/h".into()),
    };
    let expected = if cfg!(windows) {
        r"/repo/pkg\u\h\.cargo\config.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/repo/pkg/u/h/.cargo/config.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(cargo_inputs(&at, at.folder, &[]), Err(expected.into()));
}
