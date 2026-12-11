//! `find_ruff_settings`: the project's ruff settings file for `cctao import ruff`, found by the search of
//! SPEC-engine-settings ("The project's ruff settings"), through a read probe.

use super::ruff_settings_found::RuffSettingsFound;
use super::ruff_settings_search::ruff_settings_search;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// The first ruff settings file from `folder` up to and including `top` (the repository's top), never above it, as
/// `ruff_settings_search` finds it, read as an absolute path, with how far above `folder` it sits and the other
/// settings files in its folder (`not_read`). `read` gives a file's bytes, None when it is absent; the disk is
/// reached only through it.
///
/// Ok(None) when no folder from `folder` to `top` holds one, and when `folder` is not under `top`: the import never
/// takes settings from outside the repository. Err, one line naming the file and why, when the file found is not
/// UTF-8 TOML (a `pyproject.toml` that does not read stops the search there).
pub(crate) fn find_ruff_settings(
    folder: &Path,
    top: &Path,
    read: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Result<Option<RuffSettingsFound>, String> {
    let Ok(below) = folder.strip_prefix(top) else { return Ok(None) };
    let Some((file, up, bytes)) = ruff_settings_search(below, &|path| Ok::<_, String>(read(&top.join(path))))? else {
        return Ok(None);
    };
    let not_read = others_beside(&file, read, top).into_iter().map(|other| top.join(other)).collect();
    let found = settings_in(&top.join(&file), file.ends_with("pyproject.toml"), bytes)?;
    Ok(found.map(|found| RuffSettingsFound { up, not_read, ..found }))
}

/// The settings files after `first` (relative to `top`) in its folder, in the search's order: the search run again
/// on that folder alone, each file it gives hidden from the next run, until it gives none.
fn others_beside(first: &Path, read: &dyn Fn(&Path) -> Option<Vec<u8>>, top: &Path) -> Vec<PathBuf> {
    let dir = first.parent().unwrap_or(Path::new(""));
    let mut seen = vec![first.to_path_buf()];
    loop {
        let probe = |path: &Path| {
            let hidden = path.parent() != Some(dir) || seen.iter().any(|file| file == path);
            Ok::<_, ()>(if hidden { None } else { read(&top.join(path)) })
        };
        match ruff_settings_search(dir, &probe) {
            Ok(Some((file, _, _))) => seen.push(file),
            _ => return seen.split_off(1),
        }
    }
}

/// The file's ruff settings; None for a `pyproject.toml` without a `tool.ruff` table, which the search never gives.
fn settings_in(file: &Path, pyproject: bool, bytes: Vec<u8>) -> Result<Option<RuffSettingsFound>, String> {
    let shown = file.display();
    let text = String::from_utf8(bytes).map_err(|_| format!("{shown} does not read: not UTF-8"))?;
    let table = text.parse::<Table>().map_err(|error| {
        // toml's message spans several lines (the source excerpt); its first line says what is wrong.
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
    Ok(Some(RuffSettingsFound { file, pyproject, text, settings, up: 0, not_read: Vec::new() }))
}
