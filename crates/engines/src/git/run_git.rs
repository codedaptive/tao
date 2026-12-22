use super::{
    change_adds_of, co_change_of, line_refs_of, run_change_adds_with, run_co_change_with, run_git_with,
    run_line_refs_with,
};
use crate::change_of::change_of;
use crate::entry::Entry;
use crate::host::Host;
use crate::probed_version::probed_version;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) fn run_git(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    match rule.check.as_str() {
        "co_change" => run_co_change_with(&co_change_of, entry, rule, folder, host),
        "line_refs" => run_line_refs_with(&line_refs_of, &change_of, probed_version, entry, rule, folder, host),
        "change_adds" => run_change_adds_with(&change_adds_of, entry, rule, folder, host),
        _ => run_git_with(&change_of, entry, rule, folder, host),
    }
}
