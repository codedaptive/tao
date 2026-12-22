use crate::file_error::file_error;
use ports::FileError;
use std::fs;
#[cfg(windows)]
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};

pub(crate) fn remove_entry_itself(path: &Path) -> Result<(), FileError> {
    if program_path::folder_marked(path) {
        let itself: PathBuf = path.components().collect();
        if !itself.symlink_metadata().map_err(file_error)?.is_dir() {
            return Err(FileError::NotAFolder);
        }
        return fs::remove_dir(&itself).map_err(file_error);
    }
    let ty = path.symlink_metadata().map_err(file_error)?.file_type();
    #[cfg(windows)]
    if ty.is_symlink_dir() {
        return fs::remove_dir(path).map_err(file_error);
    }
    if ty.is_dir() {
        return fs::remove_dir(path).map_err(file_error);
    }
    fs::remove_file(path).map_err(file_error)
}
