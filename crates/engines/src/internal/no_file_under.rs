use crate::ast_grep::rule_extensions_at;
use crate::covers::covers;
use crate::narrow_keep::narrow_keep;
use rules::{Engine, RelPath, Rule};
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
            let extensions = rule_extensions_at(rule, folder, file_port, settings);
            !candidates.any(|file| extensions.keeps(Path::new(file.as_str())))
        }
        engine => {
            let keep = narrow_keep(engine);
            !candidates.any(|file| keep(Path::new(file.as_str())))
        }
    }
}
