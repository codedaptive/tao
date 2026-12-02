//! `group_threshold`: the threshold folder one run pass of a shared group carries for every member's run.

use crate::entry::{threshold_run, ThresholdRun};
use crate::entry_of::entry_of;
use crate::sets_dir_threshold::sets_dir_threshold;
use crate::types::Stop;
use rules::Rule;
use std::path::Path;

/// With `folder` resolved, the `threshold_run` of the first rule at `pending` for which `sets_dir_threshold` holds
/// (clippy's `max_nesting`), when it gives one. `shares_with` lets such rules share only when they set the same value,
/// so the first one's folder serves the whole pass. None when no pending rule sets one, when `folder` is unresolved,
/// or when `threshold_run` fails: that rule's own flow then fails with the same error, and the others run as they
/// would alone. The value holds the temporary folder alive, so it is dropped right after the pass.
pub(crate) fn group_threshold(
    rules: &[&Rule],
    pending: &[usize],
    folder: Result<&Path, &Stop>,
) -> Option<ThresholdRun> {
    let folder = folder.ok()?;
    let rule = pending.iter().map(|at| rules[*at]).find(|rule| sets_dir_threshold(rule))?;
    threshold_run(entry_of(rule.engine), rule, folder).ok().flatten()
}
