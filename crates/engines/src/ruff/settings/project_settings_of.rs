use super::{ProjectSettings, Silencer, SilencerSource};
use crate::folded::folded;
use crate::ruff::ruff_table;
use ports::FileError;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

const SILENCING: [(&str, bool); 4] =
    [("ignore", false), ("extend-ignore", false), ("per-file-ignores", true), ("extend-per-file-ignores", true)];

pub(crate) fn project_settings_of(
    path: &Path,
    read: &dyn Fn(&Path) -> Result<String, FileError>,
) -> Result<ProjectSettings, String> {
    let chain = chain_of(path, read)?;
    let mut selectors = Vec::new();
    for (_, table) in chain.iter().rev() {
        selectors = select(selectors, table);
        if let Some(lint) = table.get("lint").and_then(Value::as_table) {
            selectors = select(selectors, lint);
        }
    }
    let silencers = chain.iter().flat_map(|(file, table)| silencers_in(file, table)).collect();
    Ok(ProjectSettings {
        path: folded(path),
        chain: chain.into_iter().map(|(file, _)| file).collect(),
        selectors,
        silencers,
    })
}

fn chain_of(path: &Path, read: &dyn Fn(&Path) -> Result<String, FileError>) -> Result<Vec<(PathBuf, Table)>, String> {
    let mut chain = Vec::new();
    let mut seen = HashSet::new();
    let mut next = Some(folded(path));
    while let Some(file) = next {
        if !seen.insert(file.clone()) {
            return Err(format!("the ruff settings {} extend themselves", file.display()));
        }
        let text = read(&file)
            .map_err(|error| format!("cannot read the ruff settings {}: {error}", file.display()))?;
        let pyproject = file.file_name().is_some_and(|name| name == "pyproject.toml");
        let table = ruff_table(&text, pyproject)
            .map_err(|error| format!("cannot read the ruff settings {}: {error}", file.display()))?
            .unwrap_or_default();
        next = match table.get("extend") {
            None => None,
            Some(Value::String(extend)) => Some(folded(&file.parent().unwrap_or(Path::new("")).join(extend))),
            Some(_) => return Err(format!("the ruff settings {} have an extend that is not a path", file.display())),
        };
        chain.push((file, table));
    }
    Ok(chain)
}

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
                (Some(Value::Array(items)), false) => {
                    found.extend(strings(items).into_iter().map(|item| entry(None, vec![item])))
                }
                (Some(Value::Table(globs)), true) => found.extend(
                    globs.iter().filter_map(|(glob, items)| Some(entry(Some(glob), strings(items.as_array()?)))),
                ),
                _ => {}
            }
        }
    }
    found
}

fn strings(list: &[Value]) -> Vec<String> {
    list.iter().filter_map(|item| item.as_str().map(str::to_string)).collect()
}
