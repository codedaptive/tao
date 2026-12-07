//! `CargoPackage`: one package of `cargo metadata`'s answer, its name, its id, whether it is a default member, and the
//! paths it depends on.

use std::path::PathBuf;

/// One package as cargo printed it: its `name` (what `cargo -p` takes), its `id` (cargo's package ID, as printed),
/// `default` (true when `id` is in the answer's top-level `workspace_default_members`: the packages a cargo command
/// with no `-p`, run where the metadata ran, selects), its `manifest_path`, and the `path` of every dependency entry
/// that carries one (of every kind, normal, dev and build, and every target), in cargo's order. Paths are as printed:
/// absolute, not canonicalized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoPackage {
    pub name: String,
    pub id: String,
    pub default: bool,
    pub manifest: PathBuf,
    pub path_deps: Vec<PathBuf>,
}
