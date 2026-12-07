//! `LayerPackage`: one package as a layers engine's tool answered for it.

use std::path::PathBuf;

/// One package: its manifest (absolute, canonical) and the folders of its path dependencies (absolute, canonical
/// when they exist), in the order the tool gave them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LayerPackage {
    pub(crate) manifest: PathBuf,
    pub(crate) deps: Vec<PathBuf>,
}
