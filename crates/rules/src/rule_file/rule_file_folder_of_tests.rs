// codechi:test zut

use crate::RuleFile;
use std::path::Path;

#[test]
fn folder_of() {
    let rows = [
        ("nested", "a/b/tao.toml", "a/b"),
        ("bare", "tao.toml", "."),
        ("at root", "/tao.toml", "/"),
        ("root itself", "/", "."),
        ("empty", "", "."),
    ];
    for (label, input, expected) in rows {
        assert_eq!(RuleFile::folder_of(Path::new(input)), Path::new(expected), "{label}");
    }
}
