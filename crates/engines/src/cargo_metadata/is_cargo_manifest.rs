//! `is_cargo_manifest`: whether a file is a Cargo manifest cargo metadata is asked about.

use std::path::Path;

/// True when `path`'s file name is exactly `Cargo.toml`, in any folder; cargo reads no other name as a manifest.
pub fn is_cargo_manifest(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "Cargo.toml")
}
