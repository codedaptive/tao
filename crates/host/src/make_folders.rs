use crate::file_error::file_error;
use ports::FileError;
use std::fs;
use std::path::Path;

pub(crate) fn make_folders(dir: &Path) -> Result<(), FileError> {
    match fs::create_dir_all(dir).map_err(file_error) {
        Err(FileError::Exists | FileError::NotAFolder) if dir.is_dir() => Ok(()),
        Err(FileError::Exists) => Err(FileError::NotAFolder),
        Err(FileError::NotFound) if dir.ancestors().any(Path::is_file) => Err(FileError::NotAFolder),
        result => result,
    }
}
