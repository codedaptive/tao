use crate::look_why::LookWhy;
use crate::metadata_refusal::metadata_refusal;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(super) fn reach_folder(path: PathBuf) -> Result<Option<PathBuf>, (PathBuf, String)> {
    let looked = match fs::symlink_metadata(&path) {
        Ok(looked) => looked,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err((path, e.to_string())),
    };
    match metadata_refusal(&looked, true) {
        None => Ok(Some(path)),
        Some(LookWhy::SymbolicLink | LookWhy::ReparsePoint) => reached_folder(&path).map(Some).map_err(|why| (path, why)),
        Some(why) => Err((path, why.to_string())),
    }
}

fn reached_folder(path: &Path) -> Result<PathBuf, String> {
    match fs::metadata(path) {
        Ok(target) if target.is_dir() => fs::canonicalize(path).map_err(|e| e.to_string()),
        Ok(_) => Err(LookWhy::NotAFolder.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(LookWhy::ReachesNothing.to_string()),
        Err(e) => Err(e.to_string()),
    }
}
