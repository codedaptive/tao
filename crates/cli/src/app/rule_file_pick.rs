//! `rule_file_pick`: the commit that made one loosening of the rule file, among a change's steps.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::pick_commit::pick_commit;
use rules::{Loosening, RuleFile};

/// `pick_commit` for `loosening`, a loosening of now's rule file against `base`'s (SPEC-baseline, "Who made it"): a
/// step made it when it has a rule file and so does its parent, and `rules::loosened` from the parent's to its own
/// lists a loosening equal to it in every field; a step holds it when it has a rule file and `rules::loosened` from
/// `base` to it lists one.
pub(crate) fn rule_file_pick(base: &RuleFile, loosening: &Loosening, steps: &[CommitStep]) -> CommitPick {
    let made = |_: usize, step: &CommitStep| match (&step.parent_file, &step.file) {
        (Some(parent), Some(file)) => rules::loosened(parent, file).contains(loosening),
        _ => false,
    };
    let holds =
        |_: usize, step: &CommitStep| step.file.as_ref().is_some_and(|file| rules::loosened(base, file).contains(loosening));
    pick_commit(steps, &made, &holds)
}
