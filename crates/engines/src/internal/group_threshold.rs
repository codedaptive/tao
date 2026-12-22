use crate::entry::{threshold_run, ThresholdRun};
use crate::entry_of::entry_of;
use crate::sets_dir_threshold::sets_dir_threshold;
use crate::types::Stop;
use ports::Files;
use rules::Rule;
use std::path::Path;

pub(crate) fn group_threshold<'a>(
    rules: &[&Rule],
    pending: &[usize],
    folder: Result<&Path, &Stop>,
    files: &'a dyn Files,
) -> Option<ThresholdRun<'a>> {
    let folder = folder.ok()?;
    let rule = pending.iter().map(|at| rules[*at]).find(|rule| sets_dir_threshold(rule))?;
    threshold_run(entry_of(rule.engine), rule, folder, files).ok().flatten()
}
