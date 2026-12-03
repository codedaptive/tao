//! `base_only`: a check's `only` paths widened for the base by the files renamed since it. It runs git, so it has no
//! unit-test sibling: its proof is the zone integration tests in tests/base_run.rs.

use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::widened_only::widened_only;
use ccvcslib::{ChangesSince, GitVcs, Revision, Vcs};
use rules::RelPath;
use std::path::Path;

/// `only` widened (`widened_only`) by ccvcslib's `changes` from `revision` to the working tree, asked at the head's
/// rule folder `folder`, which runs with `--relative`, so its paths are relative to `folder`, as `only`'s are. An
/// empty `only` (the whole folder) stays empty and runs no git. A git error is `git_stop`'s `Stop`.
pub(crate) fn base_only(folder: &Path, revision: &Revision, only: &[RelPath]) -> Result<Vec<RelPath>, Stop> {
    if only.is_empty() {
        return Ok(Vec::new());
    }
    // `changes` answers None only for `LastRevision`; for a revision, None would mean no paths.
    let changes = GitVcs::default()
        .changes(folder, &ChangesSince::Revision(revision.clone()))
        .map_err(|err| git_stop(err, procio::which))?;
    Ok(widened_only(only, &changes.map(|changes| changes.paths).unwrap_or_default()))
}
