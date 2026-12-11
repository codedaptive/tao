//! `ImportWorld::real`: the world wired to the real git, home folder and clock.

use super::git_toplevel::git_toplevel;
use super::import_world::ImportWorld;
use super::now_secs::now_secs;
use crate::home_folder::home_folder;

impl ImportWorld<'static> {
    /// `git_toplevel`, `home_folder()` and `now_secs`. `run` uses it; the ZITs of `run_import` pass their own.
    pub(crate) fn real() -> ImportWorld<'static> {
        ImportWorld { toplevel: &git_toplevel, home: home_folder(), now: &now_secs }
    }
}
