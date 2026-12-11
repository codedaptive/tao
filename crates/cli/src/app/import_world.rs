//! `ImportWorld`: what `cctao import ruff` reaches outside the project's files: git, the home folder and the clock.

use ccvcslib::VcsError;
use std::path::{Path, PathBuf};

/// The seams of `run_import`: `toplevel` gives the top of the repository holding a folder, `home` is the home folder
/// (None when its variable is not set), `now` the time in whole seconds since the Unix epoch. The project's files and
/// the record under `home` are read and written on the disk itself. `ImportWorld::real` wires the real ones.
pub(crate) struct ImportWorld<'a> {
    pub(crate) toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, VcsError>,
    pub(crate) home: Option<PathBuf>,
    pub(crate) now: &'a dyn Fn() -> u64,
}
