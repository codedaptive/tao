//! `StrippedCopy`: a temporary copy of a project's ruff settings chain with the silencers removed. It has no unit test of
//! its own: ruff/integration/stripped_copy_write_tests.rs proves it, with real files.

use std::path::PathBuf;

/// A new folder holding one stripped copy of each file in a project's settings chain, each copy's `extend` naming the
/// next copy, so ruff given `path` reads the project's settings with no silencer (settings_win tao). Dropping it
/// removes the copies it made, then the folder.
#[derive(Debug)]
pub(crate) struct StrippedCopy {
    /// The copy of the chain's first file: the one ruff is given.
    pub(crate) path: PathBuf,
    /// The folder, under the system's temporary folder.
    pub(super) folder: PathBuf,
    /// The copies this value has created in `folder`.
    pub(super) files: Vec<PathBuf>,
}
