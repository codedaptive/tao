//! `git_commit_details`: what one commit stores, asked of git through ccvcslib.
//!
//! No sibling unit test: it is git wiring, covered by the zone integration test `tests/world/approvals_real.rs`.

use ccvcslib::{CommitDetails, GitEnvPolicy, GitVcs, Revision, Vcs, VcsError};
use report::Oid;
use std::path::Path;

/// Commit `oid`'s parents, author, committer and message, in the repository holding `dir`.
pub(crate) fn git_commit_details(dir: &Path, oid: &Oid) -> Result<CommitDetails, VcsError> {
    GitVcs { policy: GitEnvPolicy::Lifecycle }.commit_details(dir, &Revision(oid.as_str().to_string()))
}
