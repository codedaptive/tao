//! `run_git`: the git entry's flow for one rule, on the real change.

use super::{co_change_of, run_co_change_with, run_git_with};
use crate::change_of::change_of;
use crate::entry::Entry;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

/// A `RunFn`, the flow of `GIT`, by the rule's check: `co_change` is `run_co_change_with` reading the change with
/// `co_change_of`; any other is `run_git_with` (`test_ratio`'s flow) reading it with `change_of`, since `refused` has
/// refused every check but `test_ratio` and `co_change` before this runs. Both readers run git through ccvcslib.
pub(crate) fn run_git(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    match rule.check.as_str() {
        "co_change" => run_co_change_with(&co_change_of, entry, rule, folder, host),
        _ => run_git_with(&change_of, entry, rule, folder, host),
    }
}
