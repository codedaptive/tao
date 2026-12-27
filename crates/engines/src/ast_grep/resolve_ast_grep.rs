use super::{
    ast_grep_source_files, declared_name_hits, declared_name_of, parse_named_matches, read_rule_yaml, resolve_entries,
    NamedMatch,
};
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, narrow_cmd, Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use ports::FileError;
use crate::with_paths::with_paths;
use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) fn resolve_ast_grep(
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
    filled: &str,
    config: &str,
) -> Result<Vec<Hit>, Stop> {
    let text = match host.ports.files.read_link_info(&folder.join(config)) {
        Err(FileError::NotFound) => None,
        _ => Some(read_rule_yaml(host.ports.files, folder, config, host.settings)
            .map_err(|err| failed(format!("cannot read resolve config {config}: {err}")))?),
    };
    let entries = resolve_entries(config, text.as_deref())?;
    let files: Vec<_> = ast_grep_source_files(folder, host.ports)?.into_iter()
        .map(|path| RelPath::from_path(&path))
        .filter(|path| rule.applies(path))
        .collect();
    let declared: Vec<_> = files.iter().filter(|path| {
        entries.iter().flatten().any(|valid| declared_name_of(valid, path.as_str()).is_some())
    }).cloned().collect();
    let functions = scan_declared(entry, rule, folder, host, filled, &declared)?;
    let mut hits = Vec::new();
    for declaration in entries {
        match declaration {
            Err(what) => hits.push(Hit { path: RelPath::new(config), line: None, col: None, what }),
            Ok(valid) => hits.extend(declared_name_hits(&valid, &files, &functions)),
        }
    }
    Ok(hits)
}

fn scan_declared(
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
    filled: &str,
    declared: &[RelPath],
) -> Result<Vec<NamedMatch>, Stop> {
    if declared.is_empty() {
        return Ok(Vec::new());
    }
    let temp = TempFile::write(host.ports.files, "ast-grep", "yml", filled)
        .map_err(|err| failed(format!("cannot write the filled ast-grep rule {}: {err}", rule.check)))?;
    let cmd = entry_cmd(entry, temp.path.as_os_str(), &[], None, folder, host.ports);
    let (cmd, paths) = narrow_cmd(entry, cmd, folder, declared, host.ports.files);
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &|_, out| {
        parse_named_matches(out, folder, folder).map_err(|err| parse_failed(out, err))
    })?;
    Ok(batches.into_iter().flatten().collect())
}
