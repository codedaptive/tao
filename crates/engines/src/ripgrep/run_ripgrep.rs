use super::{ripgrep_batches, ripgrep_cmd, BUDGET};
use crate::entry::Entry;
use crate::host::Host;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::ran::ran;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use crate::under_only::under_only;
use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) fn run_ripgrep(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let files = source_files(folder, |_| true)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    let mut kept = under_only(
        files.into_iter().filter(|file| rule.applies(&RelPath::new(&file.to_string_lossy()))).collect(),
        host.only,
    )?;
    kept.sort();
    let ignore_case = rule.params.get("ignore_case").and_then(|value| value.as_bool()).unwrap_or(false);
    let mut hits = Vec::new();
    for batch in ripgrep_batches(&kept, BUDGET) {
        let out = ran(&ripgrep_cmd(entry, &rule.check, ignore_case, batch, folder), host)?;
        hits.extend((entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))?);
    }
    hits.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    Ok(hits)
}
