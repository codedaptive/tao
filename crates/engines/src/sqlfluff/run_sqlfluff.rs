use super::{is_sql_source, no_dialect, sqlfluff_cmd, unreported_files};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::repo_top::repo_top;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) fn run_sqlfluff(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, is_sql_source, host.ports)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let kept = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect(),
        host.only,
    )?;
    let home = repo_top(folder, host.ports).unwrap_or_else(|_| folder.to_path_buf());
    let out = check_run(&sqlfluff_cmd(entry, &rule.check, rule.config.as_deref(), &kept, folder, &home, host.ports), host, rule)?;
    if let Some(why) = no_dialect(&out) {
        return Err(Stop::NotAvailable { why });
    }
    if let Some(said) = (entry.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    if let Some(stderr) = unreported_files(&out, &kept) {
        return Err(Stop::Failed { code: out.code, stderr });
    }
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}
