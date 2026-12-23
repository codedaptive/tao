use super::{ast_grep_keeps, count_ast_grep, fill_params, read_rule_yaml, split_count_params};
use super::{resolve_ast_grep, split_resolve_param};
use crate::check_run::check_run;
use crate::entry::{entry_cmd, narrow_cmd, Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use crate::ParamError;
use ports::FileKind;
use rules::Rule;
use std::borrow::Cow;
use std::path::Path;

pub(crate) fn hits_ast_grep(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let check = &rule.check;
    let text = match rule.embedded_yaml() {
        Some(yaml) => Cow::Borrowed(yaml),
        None => Cow::Owned(read_rule_yaml(host.ports.files, folder, check).map_err(failed)?),
    };
    if let Some(config) = split_resolve_param(&rule.params, check).map_err(failed)? {
        let filled = fill_params(&text, &serde_json::Map::new()).map_err(|err| failed(param_why(err, check)))?;
        return resolve_ast_grep(entry, rule, folder, host, &filled, &config);
    }
    let (mode, rest) = split_count_params(&rule.params, check).map_err(failed)?;
    let filled = fill_params(&text, &rest).map_err(|err| failed(param_why(err, check)))?;
    if let Some(mode) = mode {
        return count_ast_grep(entry, rule, folder, host, &filled, &mode);
    }
    let temp = TempFile::write(host.ports.files, "ast-grep", "yml", &filled)
        .map_err(|err| failed(format!("cannot write the filled ast-grep rule {check}: {err}")))?;
    let only: Vec<_> = host
        .only
        .iter()
        .filter(|entry| {
            host.ports.files.read_info(&folder.join(entry.as_str())).is_ok_and(|info| info.kind == FileKind::Folder)
                || ast_grep_keeps(&filled, Path::new(entry.as_str()))
        })
        .cloned()
        .collect();
    let cmd = narrow_cmd(entry, entry_cmd(entry, temp.path.as_os_str(), &[], None, folder, host.ports), folder, &only, host.ports.files);
    let out = check_run(&cmd, host, rule)?;
    drop(temp);
    (entry.read)(&out, check, folder, folder).map_err(|err| parse_failed(&out, err))
}

fn param_why(err: ParamError, check: &str) -> String {
    match err {
        ParamError::Unknown { name } => format!("unknown param {{{{{name}}}}} in {check}"),
        ParamError::Bad { name, why } => format!("param {name} in {check}: {why}"),
    }
}
