use super::{ast_grep_files, fill_count_rule, rule_yaml_text, sgconfig_refusal, split_resolve_param};
use crate::types::Stop;
use crate::EnginePorts;
use rules::{Engine, RelPath, Rule};
use std::path::Path;

pub(crate) fn ast_grep_listed(
    rule: &Rule,
    folder: Option<&Path>,
    only: &[RelPath],
    ports: EnginePorts<'_>,
    settings: &[rules::RuleSetting],
) -> Option<Stop> {
    let (Engine::AstGrep, Some(folder)) = (rule.engine, folder) else { return None };
    sgconfig_refusal(folder, ports.files).ok()?;
    if split_resolve_param(&rule.params, &rule.check).ok()?.is_some() {
        return None;
    }
    let text = rule_yaml_text(rule, folder, ports.files, settings).ok()?;
    let (_, filled) = fill_count_rule(&text, &rule.params, &rule.check).ok()?;
    ast_grep_files(&filled, rule, folder, only, ports, settings).err()
}
