// codechi:test zut
use super::cargo_inputs;
use crate::reads_at::ReadsAt;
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
            read: &|path| match path.to_str()?.replace('\\', "/").as_str() {
                "/repo/pkg/Cargo.toml" => Some(text.into()),
                "/repo/Cargo.toml" | "/repo/pkg/other/Cargo.toml" => Some("[workspace]".into()),
                "/repo/.cargo/config.toml" | "/home/.cargo/config" => Some(String::new()),
                _ => None,
            },
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| (key == crate::HOME_VAR).then(|| "/home".into()),
        };
        let want = ["/repo/.cargo/config.toml", "/home/.cargo/config", "/repo/pkg/Cargo.toml"]
            .into_iter().chain(workspace).map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(cargo_inputs(&at, at.folder, &[PathBuf::from("/repo/pkg/Cargo.toml")]), want, "{text}");
    }
}
