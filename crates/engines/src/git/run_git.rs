use super::{
    change_adds_of, co_change_of, line_refs_listed, line_refs_of, run_change_adds_with, run_co_change_with, run_git_with,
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
        "co_change" => run_co_change_with(
            &|dir, base, keep| {
                Ok(co_change_of(dir, base, keep, host.ports)?.into_iter().map(|(path, line, _)| (path, line)).collect())
            },
            entry, rule, folder, host,
        ),
        "line_refs" => run_line_refs_with(
            &|dir| line_refs_listed(dir, host.ports), &line_refs_of, &|dir, base, keep| change_of(dir, base, keep, host.ports),
            probed_version, entry, rule, folder, host,
        ),
        "change_adds" => run_change_adds_with(&|dir, base, keep| change_adds_of(dir, base, keep, host.ports), entry, rule, folder, host),
        _ => run_git_with(&|dir, base, keep| change_of(dir, base, keep, host.ports), entry, rule, folder, host),
    }
}
