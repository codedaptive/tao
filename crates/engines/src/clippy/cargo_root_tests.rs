// codechi:test zut
use super::cargo_root;
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn cargo_root_uses_the_nearest_manifest_file() {
    let files = FakeFiles::new()
        .with_file("/repo/Cargo.toml", "")
        .with_file("/repo/member/Cargo.toml", "")
        .with_folder("/repo/other/Cargo.toml");
    for (folder, expected) in [
        ("/repo", Some("/repo")),
        ("/repo/member/src", Some("/repo/member")),
        ("/repo/other", Some("/repo")),
        ("/elsewhere", None),
    ] {
        assert_eq!(cargo_root(Path::new(folder), &files), Ok(expected.map(PathBuf::from)), "{folder}");
    }
}
