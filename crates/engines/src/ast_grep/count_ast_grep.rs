use super::{added_in_folder, ast_grep_files, parse_count_matches, setup_heavier_hits, CountMode};
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, Entry, TempFile};
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use crate::with_paths::with_paths;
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
    let paths = ast_grep_files(filled, rule, folder, &[], host.ports, host.settings)?;
    let temp = TempFile::write(host.ports.files, "ast-grep", "yml", filled).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot write the filled ast-grep rule {check}: {err}"),
    })?;
    let cmd = entry_cmd(entry, temp.path.as_os_str(), &[], None, folder, host.ports);
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &|_, out| {
        parse_count_matches(out).map_err(|err| parse_failed(out, err))
    })?;
    drop(temp);
    let matches: Vec<_> = batches.into_iter().flatten().collect();
    let added = added_in_folder(folder, base, &|path| rule.applies(path), host.ports)?;
    Ok(setup_heavier_hits(&matches, folder, folder, &added, mode.shared_setup.as_ref()))
}
