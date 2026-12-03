//! `make_base_copy`: a working copy of the base commit in a new folder in the system temp folder. It runs git and
//! writes the real filesystem, so it has no unit-test sibling: its proof is the zone integration tests in
//! tests/base_run.rs.

use crate::base_copy_name::base_copy_name;
use crate::failed::failed;
use crate::types::Stop;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The number of the next base copy this process makes, so two copies of one process never share a folder.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// The folder `<system temp>/cctao-base-<pid>-<n>` and the result of ccvcslib's `make_working_copy_at` asked at `top`
/// with `revision` checked out into it: the copy shares the repository's stored objects and changes nothing in it.
/// `Ok` is the made copy. A failure is `Failed` with no exit code, naming the folder and the error, with the folder
/// when this call may have made it (a checkout that fails half way leaves what it made there), and `None` when
/// something was already at its path before the call: that folder is not this call's and is never removed.
pub(crate) fn make_base_copy(top: &Path, revision: &Revision) -> Result<PathBuf, (Option<PathBuf>, Stop)> {
    let copy = std::env::temp_dir().join(base_copy_name(std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    if std::fs::symlink_metadata(&copy).is_ok() {
        return Err((None, failed(format!("cannot make the base copy {}: it already exists", copy.display()))));
    }
    match GitVcs::default().make_working_copy_at(top, revision, &copy) {
        Ok(()) => Ok(copy),
        Err(err) => {
            let stop = failed(format!("cannot make the base copy {}: {err}", copy.display()));
            Err((Some(copy), stop))
        }
    }
}
