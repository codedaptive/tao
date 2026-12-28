use super::{fill_count_rule, rule_yaml_text, RuleExtensions};
use rules::Rule;
use std::borrow::Cow;
use std::path::Path;

pub(crate) fn rule_extensions_at(
    rule: &Rule,
    folder: Option<&Path>,
    file_port: &dyn ports::Files,
    settings: &[rules::RuleSetting],
) -> RuleExtensions {
    match folder {
        Some(folder) => rule_yaml_text(rule, folder, file_port, settings).ok(),
        None => rule.embedded_yaml().map(Cow::Borrowed),
    }
    .and_then(|text| fill_count_rule(&text, &rule.params, &rule.check).ok())
    .map(|(_, filled)| RuleExtensions::of(&filled))
    .unwrap_or_default()
}
