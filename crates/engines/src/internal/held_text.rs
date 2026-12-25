use crate::config_missing::config_missing;
use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn held_text(path: &Path, files: &dyn Files) -> Result<Option<String>, FileError> {
    match files.read_text(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if config_missing(&err) => Ok(None),
        Err(err) => Err(err),
    }
}
