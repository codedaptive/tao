use crate::ast_grep::{fill_count_rule, rule_yaml_text, RuleExtensions};
use crate::covers::covers;
use crate::narrow_keep::narrow_keep;
use rules::{Engine, RelPath, Rule};
use std::borrow::Cow;
use std::path::Path;

pub(crate) fn no_file_under(
    rule: &Rule,
    files: &[RelPath],
    scripts: Option<&[RelPath]>,
    only: &[RelPath],
    folder: Option<&Path>,
    file_port: &dyn ports::Files,
    settings: &[rules::RuleSetting],
) -> bool {
    if only.is_empty() {
        return false;
    }
    let mut candidates = files.iter().filter(|file| only.iter().any(|entry| covers(entry, file)) && rule.applies(file));
    match rule.engine {
        Engine::ShellCheck => !candidates.any(|file| scripts.is_none_or(|list| list.contains(file))),
        Engine::AstGrep => {
            let yaml = match folder {
                Some(folder) => rule_yaml_text(rule, folder, file_port, settings).ok(),
                None => rule.embedded_yaml().map(Cow::Borrowed),
            };
            let filled = yaml.and_then(|text| {
                fill_count_rule(&text, &rule.params, &rule.check).ok().map(|(_, filled)| filled)
            });
            let extensions = filled.as_deref().map_or_else(RuleExtensions::default, RuleExtensions::of);
            !candidates.any(|file| extensions.keeps(Path::new(file.as_str())))
        }
        engine => {
            let keep = narrow_keep(engine);
            !candidates.any(|file| keep(Path::new(file.as_str())))
        }
    }
}
