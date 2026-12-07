//! `CommitReads`: the four git questions the approval check and `cctao rules --loosened` ask, as seams.
//!
//! No sibling unit test: it is plain data with no logic; the real wiring is covered by the zone integration test
//! `tests/world/approvals_real.rs`.

use ccvcslib::{CommitDetails, CommitSignature, VcsError};
use report::Oid;
use std::path::Path;

/// What `approval_check_at`, `loosened_entries` and `read_history` ask of git, each asked in the folder given: the real ones are
/// `git_commits_between`, `git_commit_details`, `git_commit_signature` and `git_blob_at`.
pub(crate) struct CommitReads<'a> {
    /// The commits the head reaches and the base does not, oldest first: (folder, base, head).
    pub commits_between: &'a dyn Fn(&Path, &Oid, &Oid) -> Result<Vec<Oid>, VcsError>,
    /// What one commit stores: its parents and its author among them.
    pub commit_details: &'a dyn Fn(&Path, &Oid) -> Result<CommitDetails, VcsError>,
    /// git's verdict on one commit's signature, and its signer.
    pub commit_signature: &'a dyn Fn(&Path, &Oid) -> Result<CommitSignature, VcsError>,
    /// The bytes of a path (relative to the folder) in a commit; None when the commit holds no such path.
    pub blob_at: &'a dyn Fn(&Path, &Oid, &str) -> Result<Option<Vec<u8>>, VcsError>,
}
