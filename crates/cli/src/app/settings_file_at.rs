use ports::{FileError, FileKind, Files};
use std::path::Path;

pub(crate) fn settings_file_at(files: &dyn Files, path: &Path) -> Result<bool, FileError> {
    match files.read_info(path) {
        Ok(info) => Ok(info.kind == FileKind::File),
        Err(FileError::NotFound) => Ok(false),
        Err(e) => Err(e),
    }
}
