use super::{ast_grep_parse_error, NamedMatch};
use crate::rel_to_folder::rel_to_folder;
use crate::ParseError;
use procio::Output;
use serde_json::Value;
use std::path::Path;

pub(crate) fn parse_named_matches(out: &Output, cwd: &Path, folder: &Path) -> Result<Vec<NamedMatch>, ParseError> {
    let invalid = || ast_grep_parse_error(out);
    let stdout = std::str::from_utf8(&out.stdout).map_err(|_| invalid())?;
    if stdout.trim().is_empty() && out.code != Some(0) {
        return Err(invalid());
    }
    let mut matches = Vec::new();
    for row in stdout.lines().filter(|s| !s.trim().is_empty()) {
        let found: Value = serde_json::from_str(row).map_err(|_| invalid())?;
        let file = found["file"].as_str().ok_or_else(invalid)?;
        let line = found["range"]["start"]["line"].as_u64()
            .and_then(|n| u32::try_from(n).ok()).and_then(|n| n.checked_add(1)).ok_or_else(invalid)?;
        let name = found["metaVariables"]["single"]["NAME"]["text"].as_str().ok_or_else(invalid)?;
        if let Some(path) = rel_to_folder(cwd, folder, file) {
            matches.push(NamedMatch { path, line, name: name.to_owned() });
        }
    }
    Ok(matches)
}
