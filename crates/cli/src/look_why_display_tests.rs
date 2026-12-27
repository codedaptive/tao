// codechi:test zut
use crate::look_why::LookWhy;

#[test]
fn display() {
    for (name, why, expected) in [
        ("reparse", LookWhy::ReparsePoint, "is a reparse point"),
        ("symlink", LookWhy::SymbolicLink, "is a symbolic link"),
        ("folder", LookWhy::NotAFolder, "is not a folder"),
        ("file", LookWhy::NotAFile, "is not a file"),
        ("dangling", LookWhy::ReachesNothing, "is a link that reaches nothing"),
    ] {
        assert_eq!(why.to_string(), expected, "{name}");
    }
}
