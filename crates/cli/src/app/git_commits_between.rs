//! `git_commits_between`: the commits a head reaches and a base does not, asked of git through ccvcslib.
//!
//! No sibling unit test: it is git wiring, covered by the zone integration test `tests/world/approvals_real.rs`.

use super::oid_of_revision::oid_of_revision;
use ccvcslib::{GitEnvPolicy, GitVcs, Revision, Vcs, VcsError};
use report::Oid;
use std::path::Path;

/// The commits `head` reaches and `base` does not, in the repository holding `dir`, every parent before its
/// children (oldest first); git's answer that is not a commit id is an error.
pub(crate) fn git_commits_between(dir: &Path, base: &Oid, head: &Oid) -> Result<Vec<Oid>, VcsError> {
    let revisions = GitVcs { policy: GitEnvPolicy::Lifecycle }.commits_between(
        dir,
        &Revision(base.as_str().to_string()),
        &Revision(head.as_str().to_string()),
    )?;
    let mut oids = Vec::with_capacity(revisions.len());
    for revision in revisions {
        oids.extend(oid_of_revision(Some(revision))?);
    }
    Ok(oids)
}
