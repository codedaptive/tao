use super::ast_grep_keeps;
use crate::no_file_under::no_file_under;
use crate::no_script::no_script;
use crate::operand::operand;
use crate::source_files::source_files;
use crate::types::Stop;
use crate::under_only::under_only;
use crate::EnginePorts;
use rules::{RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::ffi::OsString;
use std::path::{Component, Path};

pub(crate) fn ast_grep_files(
    filled: &str,
    rule: &Rule,
    folder: &Path,
    only: &[RelPath],
    ports: EnginePorts<'_>,
) -> Result<Vec<OsString>, Stop> {
    let files: Vec<_> = source_files(folder, |_| true, ports)?.into_iter().filter(|path| !has_dot_name(path)).collect();
    let checked: Vec<_> = files.iter().filter(|path| ast_grep_keeps(filled, path)).cloned().collect();
    let handed = if only.is_empty() {
        if let Some(stop) = no_script(rule, &checked) {
            return Err(stop);
        }
        files
    } else {
        let listed: Vec<_> = files.iter().map(|path| RelPath::from_path(path)).collect();
        let cut = under_only(checked, only)?;
        if cut.is_empty() || no_file_under(rule, &listed, None, only, Some(folder), ports.files) {
            return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
        }
        cut
    };
    Ok(handed.iter().map(|file| operand(file)).collect())
}

fn has_dot_name(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::Normal(name) if name.as_encoded_bytes().starts_with(b".")))
}
