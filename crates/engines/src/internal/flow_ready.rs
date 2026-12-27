use crate::entry::lacks_why;
use crate::entry_of::entry_of;
use crate::host::Host;
use crate::no_file_listed::no_file_listed;
use crate::types::{EngineVersion, Stop};
use crate::unavailable::unavailable;
use rules::{Rule, ONLY_WITH_BASE_WHY};
use std::path::{Path, PathBuf};

pub(crate) fn flow_ready<'a>(
    rule: &Rule,
    folder: Result<&'a Path, &Stop>,
    host: &Host,
    versions: &[EngineVersion],
    scripts: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
) -> Result<&'a Path, Stop> {
    if let Some(why) = no_file_listed(rule, folder.ok(), host.only, scripts, host.ports, host.settings) {
        return Err(Stop::NoFiles { why });
    }
    if rule.only_with_base && host.base.is_none() {
        return Err(Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() });
    }
    if let Some(stop) = unavailable(rule.engine, folder.ok(), host.on_path, host.ports) {
        return Err(stop);
    }
    let entry = entry_of(rule.engine);
    let probed = versions.iter().find(|probed| probed.engine == rule.engine).filter(|_| folder.is_ok());
    if let Some(why) = probed.and_then(|probed| lacks_why(entry, Some(rule), probed.version.as_deref())) {
        return Err(Stop::NotAvailable { why });
    }
    folder.map_err(Stop::clone)
}
