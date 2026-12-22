// codechi:test zut
use super::cargo_inputs;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn cargo_inputs_cases() {
    let rows = [
        ("[workspace]", None),
        ("[package]", Some("/repo/Cargo.toml")),
        ("[package]\nworkspace = 'other'", Some("/repo/pkg/other/Cargo.toml")),
    ];
    for (text, workspace) in rows {
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"), top: Path::new("/repo"), files: &[],
            fs: &FakeFiles::new()
                .with_file("/repo/pkg/Cargo.toml", text)
                .with_file("/repo/Cargo.toml", "[workspace]")
                .with_file("/repo/pkg/other/Cargo.toml", "[workspace]")
                .with_file("/repo/.cargo/config.toml", "")
                .with_file("/home/.cargo/config", ""),
            env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
        };
        let want = ["/repo/.cargo/config.toml", "/home/.cargo/config", "/repo/pkg/Cargo.toml"]
            .into_iter().chain(workspace).map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(cargo_inputs(&at, at.folder, &[PathBuf::from("/repo/pkg/Cargo.toml")]), want, "{text}");
    }
}
