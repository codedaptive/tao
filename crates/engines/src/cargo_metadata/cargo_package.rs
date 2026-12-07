//! `CargoPackage`: one package of `cargo metadata`'s answer, its name and the paths it depends on.

use std::path::PathBuf;

/// One package as cargo printed it: its `name` (what `cargo -p` takes), its `manifest_path`, and the `path` of every
/// dependency entry that carries one (of every kind, normal, dev and build, and every target), in cargo's order. Paths
/// are as printed: absolute, not canonicalized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoPackage {
    pub name: String,
    pub manifest: PathBuf,
    pub path_deps: Vec<PathBuf>,
}
