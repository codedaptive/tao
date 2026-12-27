use super::reach_folder;
use std::path::{Path, PathBuf};

pub(crate) fn follow_folders(home: &Path, folders: &[&str]) -> Result<Option<PathBuf>, (PathBuf, String)> {
    let mut path = home.to_path_buf();
    for folder in folders {
        let Some(next) = reach_folder(path.join(folder))? else { return Ok(None) };
        path = next;
    }
    Ok(Some(path))
}
