//! `base_copy_guard`: the base copy and the links made in it, removed when the guard drops. It writes the real
//! filesystem, so it has no unit-test sibling: its proof is the zone integration test in
//! src/internal/integration/base_copy_guard_tests.rs.

use crate::remove_base_copy::remove_base_copy;
use std::fs;
use std::path::PathBuf;

/// The base copy a call made (`copy`, `None` until the call knows it made the folder) and the links made in it
/// (`links`). Dropping the guard removes them, on return and on unwind alike, so a panic inside the run still leaves
/// no copy behind.
#[derive(Default)]
pub(crate) struct BaseCopyGuard {
    pub(crate) links: Vec<PathBuf>,
    pub(crate) copy: Option<PathBuf>,
}

impl Drop for BaseCopyGuard {
    /// Runs on return and on unwind: when `copy` is set and something is at its path (`symlink_metadata`),
    /// `remove_base_copy` removes each link as a link, never followed, then the copy. With no `copy`, nothing is
    /// removed.
    fn drop(&mut self) {
        if let Some(copy) = self.copy.as_deref().filter(|copy| fs::symlink_metadata(copy).is_ok()) {
            remove_base_copy(copy, &self.links);
        }
    }
}
