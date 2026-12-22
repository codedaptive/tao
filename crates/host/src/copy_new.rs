use crate::file_error::file_error;
use crate::write_new::write_new;
use ports::FileError;
use std::fs;
use std::path::Path;

pub(crate) fn copy_new(from: &Path, to: &Path) -> Result<(), FileError> {
    let meta = from.metadata().map_err(file_error)?;
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    #[cfg(windows)]
    if to.symlink_metadata().is_ok() {
        return Err(FileError::Exists);
    }
    write_new(to, &fs::read(from).map_err(file_error)?).map_err(file_error)?;
    fs::set_permissions(to, meta.permissions()).map_err(file_error)
}
