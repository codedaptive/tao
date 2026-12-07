//! `moved_path`: a path a compile database names under the head's top, named under the copy's top instead.

use std::path::{Component, Path, PathBuf};

/// `path` joined to `folder` when relative (an absolute `path` as given), made lexical (`.` parts dropped, each `..`
/// removing the part before it, never above the root or prefix; the filesystem is not read), then: when it is a
/// `heads` entry or lies under one by whole components, `copy_top` joined with the rest; else None. An empty `path`
/// is None. Lexical, not canonical: a `..` taken from a folder the copy links would lead back into the head, so it
/// is resolved by text against the folder as the head's build saw it.
pub(crate) fn moved_path(path: &str, folder: &Path, heads: &[PathBuf], copy_top: &Path) -> Option<PathBuf> {
    if path.is_empty() {
        return None;
    }
    let mut full = PathBuf::new();
    for part in folder.join(path).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(full.components().next_back(), Some(Component::Normal(_))) {
                    full.pop();
                }
            }
            other => full.push(other),
        }
    }
    let rest = heads.iter().find_map(|head| full.strip_prefix(head).ok())?;
    // Joining an empty rest would add a trailing separator to the copy's top.
    Some(if rest.as_os_str().is_empty() { copy_top.to_path_buf() } else { copy_top.join(rest) })
}
