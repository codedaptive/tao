//! `is_swift_manifest`: whether a file is a Swift package manifest SwiftPM is asked about.

use std::path::Path;

/// True when `path`'s file name is exactly `Package.swift`, in any folder.
pub fn is_swift_manifest(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "Package.swift")
}
