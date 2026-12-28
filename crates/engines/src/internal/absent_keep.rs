use crate::ast_grep::{has_dot_name, rule_extensions_at};
use crate::narrow_keep::narrow_keep;
use crate::shellcheck::is_shell_extension;
use rules::{Engine, Rule};
use std::path::Path;

pub(crate) fn absent_keep(
    rule: &Rule,
    folder: &Path,
    file_port: &dyn ports::Files,
    settings: &[rules::RuleSetting],
) -> Box<dyn Fn(&Path) -> bool> {
    match rule.engine {
        Engine::ShellCheck => Box::new(|path| path.extension().is_some_and(is_shell_extension)),
        Engine::AstGrep => {
            let extensions = rule_extensions_at(rule, Some(folder), file_port, settings);
            Box::new(move |path| !has_dot_name(path) && extensions.keeps(path))
        }
        engine => Box::new(narrow_keep(engine)),
    }
}
