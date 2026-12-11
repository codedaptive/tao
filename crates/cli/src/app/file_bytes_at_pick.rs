//! `file_bytes_at_pick`: `file_bytes_pick` over a file's bytes as a reader gives them at each commit.
//!
//! No sibling unit test: it reads the bytes and hands them to `file_bytes_pick`, which decides and has its own tests;
//! its callers' git wiring is covered by `run_loosened_tests.rs` and the integration test `tests/world/rules_loosened_real.rs`.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::file_bytes_pick::file_bytes_pick;
use ccvcslib::VcsError;
use report::Oid;

/// `file_bytes_pick` over a file's bytes as `bytes` reads them at each step, its parent and the base (None when the
/// commit holds no such path).
pub(super) fn file_bytes_at_pick(
    steps: &[CommitStep],
    base_oid: &Oid,
    bytes: &dyn Fn(&Oid) -> Result<Option<Vec<u8>>, VcsError>,
) -> Result<CommitPick, VcsError> {
    let at_steps = steps
        .iter()
        .map(|step| Ok((bytes(&step.id)?, step.parent.as_ref().map(bytes).transpose()?.flatten())))
        .collect::<Result<Vec<_>, VcsError>>()?;
    Ok(file_bytes_pick(steps, &bytes(base_oid)?, &at_steps))
}
