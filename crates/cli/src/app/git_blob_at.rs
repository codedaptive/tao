//! `git_blob_at`: the bytes of a path in a commit, asked of git through ccvcslib.
//!
//! No sibling unit test: it is git wiring, covered by the ZITs `tests/world/approvals_real.rs` and
//! `tests/world/rules_loosened_real.rs`.

use ccvcslib::{GitEnvPolicy, GitVcs, Revision, Vcs, VcsError};
use report::Oid;
use std::path::Path;

/// The bytes of `path` (relative to `dir`) in commit `oid`; None when the commit holds no such path.
pub(crate) fn git_blob_at(dir: &Path, oid: &Oid, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
    GitVcs { policy: GitEnvPolicy::Lifecycle }.file_bytes_at_revision(dir, &Revision(oid.as_str().to_string()), path)
}
