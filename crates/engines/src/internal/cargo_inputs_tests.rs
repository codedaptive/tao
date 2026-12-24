// codechi:test zut
use crate::cargo_inputs::cargo_inputs;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::{Path, PathBuf};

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
    let cases = rows.into_iter().map(|row| ("manifest", FakeFiles::new(), row));
    for (name, files, (manifest, text, workspace)) in cases.chain([
        ("unreadable explicit workspace", FakeFiles::new().with_failing_call(FilesOp::ReadBytes, 4, FileError::Outside),
            ("/repo/pkg/Cargo.toml", "[package]\nworkspace = 'other'", None)),
    ]) {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &files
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
        assert_eq!(cargo_inputs(&at, at.folder, &[PathBuf::from(manifest)]), want, "{name}: {manifest}: {text}");
    }
    let manifest = PathBuf::from("/repo/pkg/Cargo.toml");
    for (name, files) in [
        ("absent manifest", FakeFiles::new()),
        ("manifest is a folder", FakeFiles::new().with_folder(&manifest)),
        ("unreadable manifest", FakeFiles::new().with_file(&manifest, "[package]")
            .with_failing_call(FilesOp::ReadBytes, 3, FileError::Outside)),
    ] {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &files.with_file("/repo/.cargo/config.toml", "").with_file("/home/.cargo/config", ""),
            env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
        };
        let want = ["/repo/.cargo/config.toml", "/home/.cargo/config"].map(PathBuf::from);
        assert_eq!(cargo_inputs(&at, at.folder, std::slice::from_ref(&manifest)), want, "{name}");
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
        let want = ["/repo/.cargo/config", config].map(PathBuf::from);
        assert_eq!(cargo_inputs(&at, Path::new("/repo/work"), &[]), want, "{name}");
    }
}
