//! `rel_to_folder`: an engine's printed path, made relative to the rule file's folder.

use program_path::strip_verbatim_disk;
use rules::RelPath;
use std::path::{Component, Path, PathBuf};

pub(crate) fn rel_to_folder(cwd: &Path, folder: &Path, raw: &str) -> Option<RelPath> {
    let full = fold(&one_form(&cwd.join(raw)));
    let inside = full.strip_prefix(one_form(folder)).ok()?;
    Some(RelPath::new(&inside.to_string_lossy()))
}

fn one_form(path: &Path) -> PathBuf {
    if cfg!(windows) { strip_verbatim_disk(path) } else { path.into() }
}

/// `path` with `.` dropped and each `..` popping the component before it. A `..` at the root stays at the root, as
/// `/..` is `/`; one with nothing to pop in a relative path is kept.
fn fold(path: &Path) -> PathBuf {
    let mut parts: Vec<Component> = Vec::new();
    for part in path.components() {
        match (part, parts.last()) {
            (Component::CurDir, _) | (Component::ParentDir, Some(Component::RootDir)) => {}
            (Component::ParentDir, Some(Component::Normal(_))) => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.into_iter().collect()
}
