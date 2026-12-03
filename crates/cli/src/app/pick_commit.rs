//! `pick_commit`: the commit that made an exception or a loosening, among a change's steps.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;

/// Among `steps` (oldest first), `Made(i)` for the newest step that is not a merge and `made` it; else `InMerge`
/// when any step `holds` it (only a merge made it); else `NotCommitted` (SPEC-rules WO-rules-10, the commit that made
/// an exception). `made` and `holds` are given each step's index with the step.
pub(crate) fn pick_commit(
    steps: &[CommitStep],
    made: &dyn Fn(usize, &CommitStep) -> bool,
    holds: &dyn Fn(usize, &CommitStep) -> bool,
) -> CommitPick {
    if let Some(i) = (0..steps.len()).rev().find(|&i| !steps[i].merge && made(i, &steps[i])) {
        return CommitPick::Made(i);
    }
    if steps.iter().enumerate().any(|(i, step)| holds(i, step)) {
        CommitPick::InMerge
    } else {
        CommitPick::NotCommitted
    }
}
