//! `moved_path`: a path a compile database names under the head's top, named under the copy's top instead.

use program_path::folded;
use std::path::{Path, PathBuf};

pub(crate) fn moved_path(path: &str, folder: &Path, heads: &[PathBuf], copy_top: &Path) -> Option<PathBuf> {
    if path.is_empty() {
        return None;
    }
    let full = folded(&folder.join(path));
    let rest = heads.iter().find_map(|head| full.strip_prefix(head).ok())?;
    Some(if rest.as_os_str().is_empty() { copy_top.to_path_buf() } else { copy_top.join(rest) })
}
