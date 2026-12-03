//! `who_of`: who made a loosening, or why no commit is named, from the commit picked.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use crate::Who;

/// For `Made(i)`, step `i`'s full id and author; else why no commit is named (SPEC-baseline, "Who made it"): `made
/// across several commits or in a merge` for `InMerge`, `not committed` for `NotCommitted`. Exactly one side is Some.
pub(crate) fn who_of(pick: CommitPick, steps: &[CommitStep]) -> (Option<Who>, Option<String>) {
    match pick {
        CommitPick::Made(i) => {
            (Some(Who { commit: steps[i].id.as_str().to_string(), author: steps[i].author.clone() }), None)
        }
        CommitPick::InMerge => (None, Some("made across several commits or in a merge".to_string())),
        CommitPick::NotCommitted => (None, Some("not committed".to_string())),
    }
}
