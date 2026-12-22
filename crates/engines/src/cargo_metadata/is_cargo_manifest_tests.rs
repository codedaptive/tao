// codechi:test zut
//! Unit test for is_cargo_manifest.rs: a file named exactly `Cargo.toml`, in any folder, is a manifest; any other name
//! is not.

use super::is_cargo_manifest;
use std::path::Path;

#[test]
fn is_cargo_manifest_cases() {
    let rows = [
        ("root", "Cargo.toml", true),
        ("nested", "crates/a/Cargo.toml", true),
        ("the lock file", "Cargo.lock", false),
        ("lower case", "cargo.toml", false),
        ("Cargo.toml as a folder", "Cargo.toml/x.rs", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_cargo_manifest(Path::new(path)), expected, "{label}");
    }
}
