use crate::file_error::file_error;
use crate::write_new::write_new;
use ports::FileError;
use std::fs;
use std::path::Path;

pub(crate) fn copy_new(from: &Path, to: &Path) -> Result<(), FileError> {
    let source = crate::unmarked::unmarked(from);
    let meta = source.metadata().map_err(file_error)?;
    if program_path::folder_marked(from) && !meta.is_dir() {
        return Err(FileError::NotAFolder);
    }
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    crate::refuse_marked_new::refuse_marked_new(to)?;
    #[cfg(windows)]
    if to.symlink_metadata().is_ok() {
        return Err(FileError::Exists);
    }
    write_new(to, &fs::read(source).map_err(file_error)?).map_err(file_error)?;
    fs::set_permissions(to, meta.permissions()).map_err(file_error)
}
