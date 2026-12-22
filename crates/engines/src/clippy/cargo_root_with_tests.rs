// codechi:test zut
use super::cargo_root_with;
use std::path::Path;

#[test]
fn cargo_root_with_cases() {
    let rows = [
        ("/repo/member", Some("/repo/member")),
        ("/repo/member/src", Some("/repo/member")),
        ("/repo/other", Some("/repo")),
        ("/elsewhere", None),
    ];
    let exists = |file: &Path| file == Path::new("/repo/Cargo.toml") || file == Path::new("/repo/member/Cargo.toml");
    for (folder, want) in rows {
        assert_eq!(cargo_root_with(Path::new(folder), exists), want.map(Path::new), "{folder}");
    }
}
