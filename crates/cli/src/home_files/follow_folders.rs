use crate::look_why::LookWhy;
use crate::metadata_refusal::metadata_refusal;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn follow_folders(
    home: &Path,
    folders: &[&str],
    make: bool,
) -> Result<Option<PathBuf>, (PathBuf, String)> {
    let mut path = home.to_path_buf();
    for folder in folders {
        path.push(folder);
        let looked = match fs::symlink_metadata(&path) {
            Ok(looked) => looked,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if !make {
                    return Ok(None);
                }
                fs::create_dir(&path).map_err(|e| (path.clone(), e.to_string()))?;
                continue;
            }
            Err(e) => return Err((path, e.to_string())),
        };
        match metadata_refusal(&looked, true) {
            None => continue,
            Some(LookWhy::SymbolicLink | LookWhy::ReparsePoint) => {
                path = reached_folder(&path).map_err(|why| (path, why))?;
            }
            Some(why) => return Err((path, why.to_string())),
        }
    }
    Ok(Some(path))
}

fn reached_folder(path: &Path) -> Result<PathBuf, String> {
    match fs::metadata(path) {
        Ok(target) if target.is_dir() => fs::canonicalize(path).map_err(|e| e.to_string()),
        Ok(_) => Err(LookWhy::NotAFolder.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(LookWhy::ReachesNothing.to_string()),
        Err(e) => Err(e.to_string()),
    }
}
