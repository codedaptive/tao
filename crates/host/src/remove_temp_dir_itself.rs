use crate::file_error::file_error;
use crate::unmarked::unmarked;
use ports::FileError;
use std::fs;
use std::path::Path;

pub(crate) fn remove_temp_dir_itself(dir: &Path) -> Result<(), FileError> {
    let itself = unmarked(dir);
    if !itself.symlink_metadata().map_err(file_error)?.is_dir() {
        return Err(FileError::NotAFolder);
    }
    fs::remove_dir_all(itself).map_err(file_error)
}
