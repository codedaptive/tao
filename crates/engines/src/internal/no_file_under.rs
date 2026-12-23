use crate::ast_grep::{ast_grep_keeps, fill_params, read_rule_yaml, split_count_params};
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
) -> bool {
    if only.is_empty() {
        return false;
    }
    let mut candidates = files.iter().filter(|file| only.iter().any(|entry| covers(entry, file)) && rule.applies(file));
    match rule.engine {
        Engine::ShellCheck => !candidates.any(|file| scripts.is_none_or(|list| list.contains(file))),
        Engine::AstGrep => {
            let yaml = rule.embedded_yaml().map(Cow::Borrowed).or_else(|| {
                read_rule_yaml(file_port, folder?, &rule.check).ok().map(Cow::Owned)
            });
            let filled = yaml.and_then(|text| {
                let (_, rest) = split_count_params(&rule.params, &rule.check).ok()?;
                fill_params(&text, &rest).ok()
            });
            !candidates.any(|file| filled.as_deref().is_none_or(|text| ast_grep_keeps(text, Path::new(file.as_str()))))
        }
        engine => {
            let keep = narrow_keep(engine);
            !candidates.any(|file| keep(Path::new(file.as_str())))
        }
    }
}
