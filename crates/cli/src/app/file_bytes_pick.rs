//! `file_bytes_pick`: the commit that changed the bytes of a file a rule names, among a change's steps.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::pick_commit::pick_commit;

/// `pick_commit` for a CheckFileChanged or ConfigFileChanged loosening (SPEC-baseline, "Who made it"), where
/// `bytes[i]` is the file at step `i` and at its parent (None where missing) and `base_bytes` the file at the base:
/// step `i` made it when it has an only parent and the two differ; it holds it when the file at it differs from the
/// base's.
pub(crate) fn file_bytes_pick(
    steps: &[CommitStep],
    base_bytes: &Option<Vec<u8>>,
    bytes: &[(Option<Vec<u8>>, Option<Vec<u8>>)],
) -> CommitPick {
    let made = |i: usize, step: &CommitStep| step.parent.is_some() && bytes[i].0 != bytes[i].1;
    let holds = |i: usize, _: &CommitStep| bytes[i].0 != *base_bytes;
    pick_commit(steps, &made, &holds)
}
