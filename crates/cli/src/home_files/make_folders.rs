use super::reach_folder;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn make_folders(home: &Path, folders: &[&str]) -> Result<PathBuf, (PathBuf, String)> {
    let mut path = home.to_path_buf();
    for folder in folders {
        let next = path.join(folder);
        path = match reach_folder(next.clone())? {
            Some(reached) => reached,
            None => {
                if let Err(e) = fs::create_dir(&next) {
                    return Err((next, e.to_string()));
                }
                next
            }
        };
    }
    Ok(path)
}
