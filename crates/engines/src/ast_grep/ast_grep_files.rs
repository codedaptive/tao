use super::{ast_grep_source_files, RuleExtensions};
use crate::no_file_under::no_file_under;
use crate::no_script::no_script;
use crate::operand::operand;
use crate::types::Stop;
use crate::under_only::under_only;
use crate::EnginePorts;
use rules::{RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::Path;

pub(crate) fn ast_grep_files(
    filled: &str,
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    ports: EnginePorts<'_>,
    settings: &[rules::RuleSetting],
) -> Result<Vec<OsString>, Stop> {
    let files = ast_grep_source_files(folder, ports)?;
    let extensions = RuleExtensions::of(filled);
    let checked: Vec<_> = files.iter().filter(|path| extensions.keeps(path)).cloned().collect();
    let handed = if only.is_empty() {
        if let Some(stop) = no_script(rule, &checked) {
            return Err(stop);
        }
        files
    } else {
        let listed: Vec<_> = files.iter().map(|path| RelPath::from_path(path)).collect();
        let cut = under_only(checked, only)?;
        if cut.is_empty() || no_file_under(rule, &listed, None, only, Some(folder), ports.files, settings) {
            return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
        }
        cut
    };
    Ok(handed.iter().map(|file| operand(file)).collect())
}
