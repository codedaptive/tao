use ports::{FileError, FileKind};
use std::path::Path;

pub(crate) fn ignore_text(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    match files.read_info(path) {
        Ok(info) if info.kind != FileKind::File => return Ok(None),
        Ok(_) => {}
        Err(FileError::NotFound) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    }
    match files.read_bytes(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(FileError::NotFound) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}
