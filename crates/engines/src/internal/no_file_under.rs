//! `no_file_under`: whether none of a rule's files lies under the paths a check is given.

use crate::covers::covers;
use crate::kept_by::kept_by;
use rules::{RelPath, Rule};
use std::path::Path;

/// True when `only` is non-empty and no file of `files` (the folder's listing, relative to the rule file's folder)
/// that some `only` entry `covers` is one `rule.applies` to and its engine's file type keeps (`kept_by`). Such a rule
/// is not run, whatever its engine: nothing of it lies under the paths. An empty `only` checks the whole folder, so
/// it says no.
pub(crate) fn no_file_under(rule: &Rule, files: &[RelPath], only: &[RelPath]) -> bool {
    let keep = kept_by(rule.engine);
    !only.is_empty()
        && !files.iter().any(|file| {
            only.iter().any(|entry| covers(entry, file)) && rule.applies(file) && keep(Path::new(file.as_str()))
        })
}
