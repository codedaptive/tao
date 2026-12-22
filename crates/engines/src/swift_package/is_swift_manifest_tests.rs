// codechi:test zut
//! Unit test for is_swift_manifest.rs: a file named exactly `Package.swift`, in any folder, is a manifest; any other
//! name is not.

use super::is_swift_manifest;
use std::path::Path;

#[test]
fn is_swift_manifest_cases() {
    let rows = [
        ("root", "Package.swift", true),
        ("nested", "Packages/Core/Package.swift", true),
        ("the resolved file", "Package.resolved", false),
        ("a backup", "Package.swift.bak", false),
        ("lower case", "package.swift", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_swift_manifest(Path::new(path)), expected, "{label}");
    }
}
