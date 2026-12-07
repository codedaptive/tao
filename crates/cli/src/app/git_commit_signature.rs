//! `git_commit_signature`: git's verdict on one commit's signature, asked through ccvcslib.
//!
//! No sibling unit test: it is git wiring, covered by the zone integration test `tests/world/approvals_real.rs`.

use ccvcslib::{CommitSignature, GitEnvPolicy, GitVcs, Revision, Vcs, VcsError};
use report::Oid;
use std::path::Path;

/// Commit `oid`'s signature verdict and signer, judged by the repository's own settings, in the repository holding
/// `dir`.
pub(crate) fn git_commit_signature(dir: &Path, oid: &Oid) -> Result<CommitSignature, VcsError> {
    GitVcs { policy: GitEnvPolicy::Lifecycle }.commit_signature(dir, &Revision(oid.as_str().to_string()))
}
