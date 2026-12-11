//! `find_ruff_settings`: the project's ruff settings file for `cctao import ruff`, found by the search of
//! SPEC-engine-settings ("The project's ruff settings"), through a read probe.

use super::ruff_settings_found::RuffSettingsFound;
use super::ruff_settings_search::{ruff_settings_search, NAMES};
use std::convert::Infallible;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// The read probe: an absolute path's bytes, Ok(None) when nothing is there, Err(why) when a file is there that cannot
/// be read. The caller's read decides what counts as there (plan_import's: a regular file, once links are followed).
type Read<'a> = &'a dyn Fn(&Path) -> Result<Option<Vec<u8>>, String>;

/// The first ruff settings file from `folder` up to and including `top` (the repository's top), never above it, as
/// `ruff_settings_search` finds it, read as an absolute path, with how far above `folder` it sits and the other
/// settings files in its folder (`not_read`, absolute, in the search's order). `read` gives an absolute path's bytes,
/// Ok(None) when nothing is there; the disk is reached only through it.
///
/// Ok(None) when no folder from `folder` to `top` holds one, and when `folder` is not under `top`: the import never
/// takes settings from outside the repository. Err, one line naming the file and why, when a settings name the
/// search reaches, or one after the found file's name in its folder, is there but cannot be read (`read` gives
/// Err(why), and `readable` makes the line "<file> cannot be read: <why>"), or when the file found is not UTF-8 TOML
/// (a `pyproject.toml` that does not read stops the search there). Only the folders the search looks in are read, so
/// an unreadable name in a folder above the found file's is left in place: ruff's own search stops at the file it
/// finds and never reaches it.
pub(crate) fn find_ruff_settings(
    folder: &Path,
    top: &Path,
    read: Read,
) -> Result<Option<RuffSettingsFound>, String> {
    let Ok(below) = folder.strip_prefix(top) else { return Ok(None) };
    let Some((file, up, bytes)) = ruff_settings_search(below, &|path| readable(&top.join(path), read))? else {
        return Ok(None);
    };
    let file = top.join(file);
    let not_read = not_read_beside(&file, read)?;
    let found = settings_in(&file, file.ends_with("pyproject.toml"), bytes)?;
    Ok(found.map(|found| RuffSettingsFound { up, not_read, ..found }))
}

/// `read` of `file`, its Err made the one line naming the file.
fn readable(file: &Path, read: Read) -> Result<Option<Vec<u8>>, String> {
    read(file).map_err(|why| format!("{} cannot be read: {why}", file.display()))
}

/// The settings files after `found`'s name in `NAMES`, in its folder, in that order: each name is read, and one that
/// is there counts when the search, shown that file alone, gives it (so a `pyproject.toml` counts only with a
/// `tool.ruff` table or when it is not UTF-8 TOML). A name `read` gives as absent (plan_import's read: a folder or a
/// symbolic link to nothing) is not named. Err when one is there but cannot be read.
fn not_read_beside(found: &Path, read: Read) -> Result<Vec<PathBuf>, String> {
    let dir = found.parent().unwrap_or(Path::new(""));
    let name = found.file_name().and_then(|name| name.to_str());
    let mut not_read = Vec::new();
    for later in NAMES.iter().skip_while(|each| Some(**each) != name).skip(1) {
        let file = dir.join(later);
        let Some(bytes) = readable(&file, read)? else { continue };
        let alone = |path: &Path| Ok::<_, Infallible>((path == Path::new(later)).then(|| bytes.clone()));
        if ruff_settings_search(Path::new(""), &alone).is_ok_and(|given| given.is_some()) {
            not_read.push(file);
        }
    }
    Ok(not_read)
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
