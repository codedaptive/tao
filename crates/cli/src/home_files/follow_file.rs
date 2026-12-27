use crate::look_why::LookWhy;
use crate::metadata_refusal::metadata_refusal;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn follow_file(path: &Path) -> Result<PathBuf, String> {
    let looked = match fs::symlink_metadata(path) {
        Ok(looked) => looked,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(path.to_path_buf()),
        Err(e) => return Err(e.to_string()),
    };
    match metadata_refusal(&looked, false) {
        None => Ok(path.to_path_buf()),
        Some(LookWhy::SymbolicLink | LookWhy::ReparsePoint) => match fs::metadata(path) {
            Ok(target) if target.is_file() => fs::canonicalize(path).map_err(|e| e.to_string()),
            Ok(_) => Err(LookWhy::NotAFile.to_string()),
            Err(e) if e.kind() == ErrorKind::NotFound => Err(LookWhy::ReachesNothing.to_string()),
            Err(e) => Err(e.to_string()),
        },
        Some(why) => Err(why.to_string()),
    }
}
