use super::ignored_entries;
use crate::git_stop::git_stop;
use crate::repo_top_or_none::repo_top_or_none;
use crate::types::Stop;
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};

pub(crate) fn ignored_python(folder: &Path) -> Result<Vec<(PathBuf, bool)>, Stop> {
    let Some(top) = repo_top_or_none(folder)? else { return Ok(Vec::new()) };
    let listed = GitVcs::default().ignored_folders(&top).map_err(|err| git_stop(err, procio::which))?;
    let mut entries = ignored_entries(&listed, &top, folder);
    entries.retain(|(path, is_folder)| !is_folder || holds_python(path));
    Ok(entries)
}

/// Whether a `.py` regular file sits anywhere below `dir`, stopping at the first. `symlink_metadata` never follows a
/// symlink, so a linked file or folder is not looked into; a folder that cannot be read holds nothing.
fn holds_python(dir: &Path) -> bool {
    let Ok(read) = std::fs::read_dir(dir) else { return false };
    read.flatten().any(|child| {
        let path = child.path();
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() => holds_python(&path),
            Ok(meta) => meta.is_file() && path.as_os_str().as_encoded_bytes().ends_with(b".py"),
            Err(_) => false,
        }
    })
}
