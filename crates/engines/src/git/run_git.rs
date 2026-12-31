use super::{
    change_adds_of, co_change_of, line_refs_listed, line_refs_of, run_change_adds_with, run_co_change_with, run_git_with,
    run_line_refs_with,
};
use crate::change_of::change_of;
use crate::entry::Entry;
use crate::host::Host;
use crate::probed_version::probed_version;
use crate::types::{Hit, Stop};
use crate::WorkerBound;
use rules::{Engine, Rule};
use std::path::Path;

pub(crate) fn run_git(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    match rule.check.as_str() {
        "co_change" => run_co_change_with(
            &|dir, base, keep| {
                let files = git_work(host, co_change_of(dir, base, keep, host.ports))?;
                Ok(files.into_iter().map(|(path, line, _)| (path, line)).collect())
            },
            entry, rule, folder, host,
        ),
        "line_refs" => run_line_refs_with(
            &|dir| git_work(host, line_refs_listed(dir, host.ports)), &line_refs_of,
            &|dir, base, keep| change_of(dir, base, keep, host.ports), probed_version, entry, rule, folder, host,
        ),
        "change_adds" => run_change_adds_with(
            &|dir, base, keep| git_work(host, change_adds_of(dir, base, keep, host.ports)), entry, rule, folder, host,
        ),
        _ => run_git_with(
            &|dir, base, keep| git_work(host, change_of(dir, base, keep, host.ports)), entry, rule, folder, host,
        ),
    }
}

fn git_work<T>(host: &Host, result: Result<T, Stop>) -> Result<T, Stop> {
    if matches!(result, Ok(_) | Err(Stop::Failed { .. })) {
        if let (Some(_), Some(runs)) = (host.ports.jobs, host.ports.worker_runs) {
            let bound = WorkerBound::Unbounded("no numeric worker control".into());
            runs.lock().unwrap_or_else(|err| err.into_inner()).push((Engine::Git, bound));
        }
    }
    result
}
