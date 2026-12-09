//! `make_base_copy`: a working copy of the base commit, the child `base` of a new folder this call makes in the
//! system temp folder. It runs git and writes the real filesystem, so it has no unit-test sibling: its proof is the
//! zone integration tests in tests/base_run.rs and tests/base_copy_owned.rs.

use crate::base_copy_name::base_copy_name;
use crate::base_copy_guard::BaseCopyGuard;
use crate::failed::failed;
use crate::types::Stop;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The number of the next base copy this process makes, so two copies of one process never share a folder.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// Makes the folder `<system temp>/cctao-base-<pid>-<n>` with `create_dir`, which fails when anything is already
/// at the path, so the folder is this call's only when it succeeds. `guard.copy` is set to that folder at once,
/// before the checkout, so the guard removes it whatever happens after. Then ccvcslib's `make_working_copy_at`,
/// asked at `top`, checks `revision` out into the child `base` of that folder: the copy shares the repository's
/// stored objects and changes nothing in it. `Ok` is the copy, `<folder>/base`. A failure is `Failed` with no exit
/// code naming the folder: `cannot make the base copy <folder>: it already exists` when something is at its path
/// (the guard is not armed, so that folder is never removed), else `cannot make the base copy <folder>: <error>`.
pub(crate) fn make_base_copy(top: &Path, revision: &Revision, guard: &mut BaseCopyGuard) -> Result<PathBuf, Stop> {
    let owned = std::env::temp_dir().join(base_copy_name(std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let cannot = |why: String| failed(format!("cannot make the base copy {}: {why}", owned.display()));
    if let Err(err) = std::fs::create_dir(&owned) {
        return Err(cannot(match err.kind() {
            ErrorKind::AlreadyExists => "it already exists".to_owned(),
            _ => err.to_string(),
        }));
    }
    guard.copy = Some(owned.clone());
    let copy = owned.join("base");
    GitVcs::default().make_working_copy_at(top, revision, &copy).map_err(|err| cannot(err.to_string()))?;
    Ok(copy)
}
