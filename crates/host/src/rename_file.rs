use crate::file_error::file_error;
use ports::FileError;
use std::fs;
use std::path::Path;

pub(crate) fn rename_file(from: &Path, to: &Path) -> Result<(), FileError> {
    let source = crate::unmarked::unmarked(from);
    let meta = source.metadata().map_err(file_error)?;
    crate::require_folder_if_marked::require_folder_if_marked(from, meta.is_dir())?;
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    crate::refuse_marked_new::refuse_marked_new(to)?;
    if to.is_dir() {
        return Err(FileError::NotAFile);
    }
    if to.parent().is_some_and(Path::is_file) {
        return Err(FileError::NotAFolder);
    }
    fs::rename(source, to).map_err(file_error)
}
