use super::{change_adds_hit, read_change_adds};
use crate::entry::{param_why, Entry};
use crate::host::Host;
use crate::rule_params::rule_params;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule, ONLY_WITH_BASE_WHY};
use std::path::Path;

pub(crate) fn run_change_adds_with(
    read: &dyn Fn(&Path, &str, &dyn Fn(&RelPath) -> bool) -> Result<Vec<(RelPath, Vec<(u32, String)>)>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let ca = read_change_adds(&rule_params(rule))
        .map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let Some(base) = host.base else {
        return Err(Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() });
    };
    let files = read(folder, base, &|path| rule.applies(path) && ca.changed.matches(path))?;
    Ok(change_adds_hit(rule, &ca, &files))
}
