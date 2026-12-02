//! `CargoPackage`: one package of `cargo metadata`'s answer, with the paths it depends on.

use std::path::PathBuf;

/// One package as cargo printed it: its `manifest_path`, and the `path` of every dependency entry that carries one
/// (of every kind, normal, dev and build, and every target), in cargo's order. Paths are as printed: absolute, not
/// canonicalized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoPackage {
    pub manifest: PathBuf,
    pub path_deps: Vec<PathBuf>,
}
