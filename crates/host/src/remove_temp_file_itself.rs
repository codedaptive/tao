use crate::file_error::file_error;
use crate::unmarked::unmarked;
use ports::FileError;
use std::fs;
use std::path::Path;

pub(crate) fn remove_temp_file_itself(file: &Path) -> Result<(), FileError> {
    let itself = unmarked(file);
    if !itself.symlink_metadata().map_err(file_error)?.is_file() {
        return Err(FileError::NotAFile);
    }
    if program_path::folder_marked(file) {
        return Err(FileError::NotAFolder);
    }
    fs::remove_file(itself).map_err(file_error)
}
