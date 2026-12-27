use crate::ast_grep::ast_grep_listed;
use crate::cargo_audit::{has_lock, lock_listed};
use crate::engine_keep::engine_keep;
use crate::engine_listed::engine_listed;
use crate::source_files::source_files;
use crate::swift_files::swift_files;
use crate::types::Stop;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn no_file_listed(
    rule: &Rule,
    folder: Option<&Path>,
    only: &[RelPath],
    scripts: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    ports: crate::EnginePorts<'_>,
    settings: &[rules::RuleSetting],
) -> Option<String> {
    let stop = engine_listed(Engine::ShellCheck, rule, folder, scripts)
        .or_else(|| engine_listed(Engine::SwiftLint, rule, folder, &|folder: &Path| swift_files(folder, ports)))
        .or_else(|| lock_listed(rule, folder, &|folder: &Path| has_lock(folder, ports.files)))
        .or_else(|| ast_grep_listed(rule, folder, only, ports, settings))
        .or_else(|| {
            let keep = engine_keep(rule.engine)?;
            engine_listed(rule.engine, rule, folder, &|folder: &Path| source_files(folder, keep, ports))
        })?;
    match stop {
        Stop::NoFiles { why } => Some(why),
        _ => None,
    }
}
