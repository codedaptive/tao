use super::{declared_name_hits, parse_named_matches, read_rule_yaml, resolve_entries};
use crate::check_run::check_run;
use crate::entry::{entry_cmd, Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::source_files::source_files;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule};
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn resolve_ast_grep(
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
    filled: &str,
    config: &str,
) -> Result<Vec<Hit>, Stop> {
    let text = match folder.join(config).symlink_metadata() {
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        _ => Some(read_rule_yaml(folder, config)
            .map_err(|err| failed(format!("cannot read resolve config {config}: {err}")))?),
    };
    let entries = resolve_entries(config, text.as_deref())?;
    let temp = TempFile::write("ast-grep", "yml", filled)
        .map_err(|err| failed(format!("cannot write the filled ast-grep rule {}: {err}", rule.check)))?;
    let out = check_run(&entry_cmd(entry, temp.path.as_os_str(), &[], None, folder), host, rule)?;
    drop(temp);
    let functions = parse_named_matches(&out, folder, folder).map_err(|err| parse_failed(&out, err))?;
    let files: Vec<_> = source_files(folder, |_| true)?.into_iter()
        .map(|path| RelPath::new(&path.to_string_lossy()))
        .filter(|path| rule.applies(path))
        .collect();
    let mut hits = Vec::new();
    for declaration in entries {
        match declaration {
            Err(what) => hits.push(Hit { path: RelPath::new(config), line: None, col: None, what }),
            Ok(valid) => hits.extend(declared_name_hits(&valid, &files, &functions)),
        }
    }
    Ok(hits)
}
