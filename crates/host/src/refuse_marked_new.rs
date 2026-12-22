use crate::file_error::file_error;
use crate::unmarked::unmarked;
use ports::FileError;
use std::path::Path;

pub(crate) fn refuse_marked_new(path: &Path) -> Result<(), FileError> {
    if !program_path::folder_marked(path) {
        return Ok(());
    }
    let meta = unmarked(path).metadata().map_err(file_error)?;
    Err(if meta.is_dir() { FileError::Exists } else { FileError::NotAFolder })
}
