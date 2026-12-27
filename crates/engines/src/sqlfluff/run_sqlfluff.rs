use super::{is_sql_source, no_dialect, sqlfluff_cmd, unreported_files};
use crate::check_batched::check_batched;
use crate::entry::Entry;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::resolved_top::resolved_top;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use crate::with_paths::with_paths;
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn run_sqlfluff(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_sql_source, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::from_path(file))).collect(),
        host.only,
    )?;
    let home = repo_top(folder, host.ports)
        .and_then(|top| resolved_top(&top, host.ports.files))
        .unwrap_or_else(|_| folder.to_path_buf());
    let cmd = sqlfluff_cmd(entry, &rule.check, rule.config.as_deref(), folder, &home, host.ports);
    let paths: Vec<_> = kept.into_iter().map(PathBuf::into_os_string).collect();
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &|batch, out| {
        if let Some(why) = no_dialect(out) {
            return Err(Stop::NotAvailable { why });
        }
        if let Some(said) = (entry.unknown)(out, &rule.check) {
            return Err(Stop::UnknownCheck { said });
        }
        let files: Vec<_> = batch.iter().map(PathBuf::from).collect();
        if let Some(stderr) = unreported_files(out, &files) {
            return Err(Stop::Failed { code: out.code, stderr });
        }
        (entry.read)(out, &rule.check, folder, folder).map_err(|err| parse_failed(out, err))
    })?;
    Ok(batches.into_iter().flatten().collect())
}
