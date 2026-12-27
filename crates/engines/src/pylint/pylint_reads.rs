use crate::config_there::config_there;
use crate::held_or_why::held_or_why;
use crate::reads_at::ReadsAt;
use crate::var_names::{HOME, PYLINTRC};
use rules::Rule;
use std::path::{Path, PathBuf};
use toml::Table;

type Counts = fn(&str) -> bool;

const RC_NAMES: [(&str, Counts); 4] =
    [("pylintrc", any), ("pylintrc.toml", has_tool_pylint), (".pylintrc", any), (".pylintrc.toml", has_tool_pylint)];

const MORE_NAMES: [(&str, Counts); 3] =
    [("pyproject.toml", has_tool_pylint), ("setup.cfg", has_pylint_section), ("tox.ini", has_pylint_section)];

pub(crate) fn pylint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    if rule.config.is_some() {
        return Ok(Vec::new());
    }
    let mut reads = Vec::new();
    for (path, counts) in candidates(at) {
        if let Some(text) = held_or_why(&path, at.fs)? {
            reads.push(path);
            if counts(&text) {
                break;
            }
        }
    }
    Ok(reads)
}

fn candidates(at: &ReadsAt) -> Vec<(PathBuf, Counts)> {
    let folder = at.folder;
    let mut list: Vec<(PathBuf, Counts)> =
        RC_NAMES.iter().chain(&MORE_NAMES).map(|(name, counts)| (folder.join(name), *counts)).collect();
    let accept: Counts = any;
    let packages =
        folder.ancestors().take_while(|dir| config_there(&dir.join("__init__.py"), at.fs)).filter_map(Path::parent);
    for dir in packages {
        list.extend(RC_NAMES.map(|(name, _)| (dir.join(name), accept)));
    }
    let nearest = folder
        .ancestors()
        .take_while(|dir| dir.starts_with(at.top))
        .map(|dir| dir.join("pyproject.toml"))
        .find(|path| config_there(path, at.fs));
    if let Some(path) = nearest.filter(|path| path.parent() != Some(folder)) {
        list.push((path, has_tool_pylint));
    }
    list.extend(user_files(at).into_iter().map(|path| (path, accept)));
    list.push((PathBuf::from("/etc/pylintrc"), any));
    list
}

fn user_files(at: &ReadsAt) -> Vec<PathBuf> {
    if let Some(path) = (at.env)(PYLINTRC).map(|name| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &name)).filter(|path| config_there(path, at.fs)) {
        return vec![path];
    }
    let home = (at.env)(HOME).filter(|home| home != "/root" && home != "~").map(|home| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &home));
    home.into_iter().flat_map(|home| [home.join(".pylintrc"), home.join(".config").join("pylintrc")]).collect()
}

fn any(_: &str) -> bool {
    true
}

fn has_tool_pylint(text: &str) -> bool {
    text.parse::<Table>().is_ok_and(|table| table.get("tool").and_then(|tool| tool.get("pylint")).is_some())
}

fn has_pylint_section(text: &str) -> bool {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix('[')?.strip_suffix(']'))
        .any(|name| name == "pylint" || name.starts_with("pylint."))
}
