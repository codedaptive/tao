use crate::file_error::file_error;
use crate::is_plain_name::is_plain_name;
use crate::unmarked::unmarked;
use crate::write_new::write_new;
use ports::FileError;
use std::path::{Path, PathBuf};

pub(crate) fn write_new_in(dir: &Path, name: &str, bytes: &[u8], mode: Option<u32>) -> Result<PathBuf, FileError> {
    if !is_plain_name(name) {
        return Err(FileError::Outside);
    }
    let itself = unmarked(dir);
    if !itself.metadata().map_err(file_error)?.is_dir() {
        return Err(FileError::NotAFolder);
    }
    let path = itself.join(name);
    write_new(&path, bytes, mode).map_err(file_error)?;
    Ok(path)
}
