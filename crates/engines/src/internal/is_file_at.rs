use crate::config_missing::config_missing;
use ports::{FileError, FileKind, Files};
use std::path::Path;

pub(crate) fn is_file_at(files: &dyn Files, path: &Path) -> Result<bool, FileError> {
    match files.read_info(path) {
        Ok(info) => Ok(info.kind == FileKind::File),
        Err(err) if config_missing(&err) && matches!(err, FileError::NotFound) => Ok(false),
        Err(err) => Err(err),
    }
}
