//! `ImportWorld::real`: the world wired to the real git, home folder, clock and ruff.

use super::git_toplevel::git_toplevel;
use super::import_world::ImportWorld;
use super::now_secs::now_secs;
use crate::home_folder::home_folder;
use engines::ruff::ruff_settings_verdict;

impl ImportWorld<'static> {
    /// `git_toplevel`, `home_folder()`, `now_secs` and `ruff_settings_verdict`. `run` uses it; the integration tests of `run_import` pass their own.
    pub(crate) fn real() -> ImportWorld<'static> {
        ImportWorld {
            toplevel: &git_toplevel,
            home: home_folder(),
            now: &now_secs,
            settings_verdict: &ruff_settings_verdict,
        }
    }
}
