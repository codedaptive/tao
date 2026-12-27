use super::read_rule_yaml;
use rules::Rule;
use std::borrow::Cow;
use std::path::Path;

pub(crate) fn rule_yaml_text<'a>(
    rule: &'a Rule,
    folder: &Path,
    files: &dyn ports::Files,
    settings: &[rules::RuleSetting],
) -> Result<Cow<'a, str>, String> {
    match rule.embedded_yaml() {
        Some(yaml) => Ok(Cow::Borrowed(yaml)),
        None => read_rule_yaml(files, folder, &rule.check, settings).map(Cow::Owned),
    }
}
