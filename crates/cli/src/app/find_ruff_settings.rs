//! `find_ruff_settings`: the project's ruff settings file for `cctao import ruff`, found by the search of
//! SPEC-engine-settings ("The project's ruff settings"), through a read probe.

use super::ruff_settings_after::ruff_settings_after;
use super::ruff_settings_found::RuffSettingsFound;
use super::ruff_settings_search::ruff_settings_search;
use crate::UsageError;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

type Read<'a> = &'a dyn Fn(&Path) -> Result<Option<Vec<u8>>, String>;

pub(crate) fn find_ruff_settings(
    folder: &Path,
    top: &Path,
    read: Read,
) -> Result<Option<RuffSettingsFound>, UsageError> {
    let refused = |what: String| UsageError { what, fix: "Fix that file, then import again.".to_string() };
    let Ok(below) = folder.strip_prefix(top) else { return Ok(None) };
    let Some((file, up, bytes)) = ruff_settings_search(below, &|path| readable(&top.join(path), read)).map_err(refused)?
    else {
        return Ok(None);
    };
    let file = top.join(file);
    let Some(found) = settings_in(&file, file.ends_with("pyproject.toml"), bytes).map_err(refused)? else {
        return Ok(None);
    };
    let after = ruff_settings_after(&file, top, read);
    if !after.is_empty() {
        let fix = "remove or merge it, then import again".to_string();
        return Err(UsageError { what: reached_after(&file, &after), fix });
    }
    Ok(Some(RuffSettingsFound { up, ..found }))
}

/// `read` of `file`, its Err made the one line naming the file.
fn readable(file: &Path, read: Read) -> Result<Option<Vec<u8>>, String> {
    read(file).map_err(|why| format!("{} cannot be read: {why}", file.display()))
}

fn reached_after(found: &Path, after: &[PathBuf]) -> String {
    let named: Vec<String> = after.iter().map(|file| file.display().to_string()).collect();
    format!(
        "another ruff settings file the search would reach once {} is renamed or cut: {}",
        found.display(),
        named.join(", ")
    )
}

fn settings_in(file: &Path, pyproject: bool, bytes: Vec<u8>) -> Result<Option<RuffSettingsFound>, String> {
    let shown = file.display();
    let text = String::from_utf8(bytes).map_err(|_| format!("{shown} does not read: not UTF-8"))?;
    let table = text.parse::<Table>().map_err(|error| {
        format!("{shown} does not read: {}", error.to_string().lines().next().unwrap_or_default())
    })?;
    let settings = if pyproject {
        match table.get("tool").and_then(|tool| tool.get("ruff")) {
            Some(Value::Table(ruff)) => ruff.clone(),
            _ => return Ok(None),
        }
    } else {
        table
    };
    let file = file.to_path_buf();
    Ok(Some(RuffSettingsFound { file, pyproject, text, settings, up: 0 }))
}
