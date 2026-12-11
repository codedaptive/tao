//! `project_settings_of`: read a project's ruff settings file and the files it extends.

use super::{ProjectSettings, Silencer, SilencerSource};
use crate::ruff::ruff_table;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// The keys that silence, in the order each table is read: ignore-type first, then per-file.
const SILENCING: [(&str, bool); 4] =
    [("ignore", false), ("extend-ignore", false), ("per-file-ignores", true), ("extend-per-file-ignores", true)];

/// The project's ruff settings starting at `path`, each file read through `read` (Some(text) for a file that exists
/// and reads). The chain is `path`, then the file each one's top-level `extend` names, joined to that file's folder
/// unless absolute, as ruff resolves it (proof e4). A `pyproject.toml` with no `tool.ruff` table reads as empty.
/// Errors: a file that does not read or parse, an `extend` that is not a string, and a file the chain reaches twice.
pub(crate) fn project_settings_of(path: &Path, read: &dyn Fn(&Path) -> Option<String>) -> Result<ProjectSettings, String> {
    let chain = chain_of(path, read)?;
    let mut selectors = Vec::new();
    for (_, table) in chain.iter().rev() {
        selectors = select(selectors, table);
        if let Some(lint) = table.get("lint").and_then(Value::as_table) {
            selectors = select(selectors, lint);
        }
    }
    let silencers = chain.iter().flat_map(|(file, table)| silencers_in(file, table)).collect();
    Ok(ProjectSettings { path: path.to_path_buf(), chain: chain.into_iter().map(|(file, _)| file).collect(), selectors, silencers })
}

/// Each file of the chain from `path` with its ruff table.
fn chain_of(path: &Path, read: &dyn Fn(&Path) -> Option<String>) -> Result<Vec<(PathBuf, Table)>, String> {
    let mut chain: Vec<(PathBuf, Table)> = Vec::new();
    let mut next = Some(path.to_path_buf());
    while let Some(file) = next {
        if chain.iter().any(|(seen, _)| *seen == file) {
            return Err(format!("the ruff settings {} extend themselves", file.display()));
        }
        let text = read(&file).ok_or_else(|| format!("cannot read the ruff settings {}", file.display()))?;
        let pyproject = file.file_name().is_some_and(|name| name == "pyproject.toml");
        let table = ruff_table(&text, pyproject)
            .map_err(|error| format!("cannot read the ruff settings {}: {error}", file.display()))?
            .unwrap_or_default();
        next = match table.get("extend") {
            None => None,
            Some(Value::String(extend)) => Some(file.parent().unwrap_or(Path::new("")).join(extend)),
            Some(_) => return Err(format!("the ruff settings {} have an extend that is not a path", file.display())),
        };
        chain.push((file, table));
    }
    Ok(chain)
}

/// `held` after one table's `select` (replaces the list) and `extend-select` (appends). A key that is not a list
/// is skipped, and so is an item that is not a string.
fn select(held: Vec<String>, table: &Table) -> Vec<String> {
    let held = match table.get("select").and_then(Value::as_array) {
        Some(list) => strings(list),
        None => held,
    };
    match table.get("extend-select").and_then(Value::as_array) {
        Some(list) => held.into_iter().chain(strings(list)).collect(),
        None => held,
    }
}

/// The silencer entries one file's table writes: the four silencing keys at the top, then under `lint`.
fn silencers_in(file: &Path, table: &Table) -> Vec<Silencer> {
    let lint = table.get("lint").and_then(Value::as_table).map(|lint| ("lint.", lint));
    let mut found = Vec::new();
    for (prefix, table) in [("", table)].into_iter().chain(lint) {
        for (key, per_file) in SILENCING {
            let entry = |glob: Option<&String>, selectors: Vec<String>| Silencer {
                source: SilencerSource::Project,
                file: Some(file.to_path_buf()),
                setting: format!("{prefix}{key}"),
                glob: glob.cloned(),
                selectors,
            };
            match (table.get(key), per_file) {
                (Some(Value::Array(items)), false) => found.extend(strings(items).into_iter().map(|item| entry(None, vec![item]))),
                (Some(Value::Table(globs)), true) => found.extend(
                    globs.iter().filter_map(|(glob, items)| Some(entry(Some(glob), strings(items.as_array()?)))),
                ),
                _ => {}
            }
        }
    }
    found
}

/// The string items of `list`, in order.
fn strings(list: &[Value]) -> Vec<String> {
    list.iter().filter_map(|item| item.as_str().map(str::to_string)).collect()
}
