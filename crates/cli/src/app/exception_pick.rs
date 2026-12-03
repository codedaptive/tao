//! `exception_pick`: the commit that made one exception, among a change's steps.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::pick_commit::pick_commit;
use rules::{Exception, RuleFile};

/// `pick_commit` for `exception`: a step holds it when its rule file holds an exception equal to it in every field,
/// and made it when it holds it and its parent's rule file does not (SPEC-rules WO-rules-10, the commit that made an
/// exception).
pub(crate) fn exception_pick(exception: &Exception, steps: &[CommitStep]) -> CommitPick {
    let in_file = |file: &Option<RuleFile>| file.as_ref().is_some_and(|rf| rf.exceptions.contains(exception));
    let holds = |_: usize, step: &CommitStep| in_file(&step.file);
    let made = |i: usize, step: &CommitStep| holds(i, step) && !in_file(&step.parent_file);
    pick_commit(steps, &made, &holds)
}
