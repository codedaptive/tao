use super::{added_in_folder, parse_count_matches, setup_heavier_hits, CountMode};
use crate::check_run::check_run;
use crate::entry::{entry_cmd, Entry, TempFile};
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use rules::{Rule, ONLY_WITH_BASE_WHY};
use std::path::Path;

pub(crate) fn count_ast_grep(
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
    filled: &str,
    mode: &CountMode,
) -> Result<Vec<Hit>, Stop> {
    let Some(base) = host.base else {
        return Err(Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() });
    };
    let check = &rule.check;
    let temp = TempFile::write(host.ports.files, "ast-grep", "yml", filled).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write the filled ast-grep rule {check}: {err}"),
    })?;
    let out = check_run(&entry_cmd(entry, temp.path.as_os_str(), &[], None, folder, host.ports), host, rule)?;
    drop(temp);
    let matches = parse_count_matches(&out).map_err(|err| parse_failed(&out, err))?;
    let added = added_in_folder(folder, base, &|path| rule.applies(path), host.ports)?;
    Ok(setup_heavier_hits(&matches, folder, folder, &added, mode.shared_setup.as_ref()))
}
