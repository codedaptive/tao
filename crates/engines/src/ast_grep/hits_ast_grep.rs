use super::{ast_grep_files, count_ast_grep, fill_count_rule, fill_params, param_why};
use super::{resolve_ast_grep, rule_yaml_text, split_resolve_param};
use crate::check_batched::check_batched;
use crate::entry::{entry_cmd, Entry, TempFile};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use crate::with_paths::with_paths;
use rules::Rule;
use std::path::Path;

pub(crate) fn hits_ast_grep(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    super::sgconfig_refusal(folder, host.ports.files)?;
    let check = &rule.check;
    let text = rule_yaml_text(rule, folder, host.ports.files, host.settings).map_err(failed)?;
    if let Some(config) = split_resolve_param(&rule.params, check).map_err(failed)? {
        let filled = fill_params(&text, &serde_json::Map::new()).map_err(|err| failed(param_why(err, check)))?;
        return resolve_ast_grep(entry, rule, folder, host, &filled, &config);
    }
    let (mode, filled) = fill_count_rule(&text, &rule.params, check).map_err(failed)?;
    if let Some(mode) = mode {
        return count_ast_grep(entry, rule, folder, host, &filled, &mode);
    }
    let paths = ast_grep_files(&filled, rule, folder, host.only, host.ports, host.settings)?;
    let temp = TempFile::write(host.ports.files, "ast-grep", "yml", &filled)
        .map_err(|err| failed(format!("cannot write the filled ast-grep rule {check}: {err}")))?;
    let cmd = entry_cmd(entry, temp.path.as_os_str(), &[], None, folder, host.ports);
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &|_, out| {
        (entry.read)(out, check, folder, folder).map_err(|err| parse_failed(out, err))
    })?;
    Ok(batches.into_iter().flatten().collect())
}
