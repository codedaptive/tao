// codechi:test zut
//! Unit test for is_rust_source.rs: a `.rs` file is a source; other extensions, upper case and no extension are not.

use super::is_rust_source;
use std::path::Path;

#[test]
fn is_rust_source_cases() {
    let rows = [
        ("rs", "src/lib.rs", true),
        ("a build script", "build.rs", true),
        ("upper case", "src/A.RS", false),
        ("another extension after", "a.rs.bak", false),
        ("a longer extension", "a.rsx", false),
        ("no extension", "rs", false),
        ("the manifest", "Cargo.toml", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_rust_source(Path::new(path)), expected, "{label}");
    }
}
