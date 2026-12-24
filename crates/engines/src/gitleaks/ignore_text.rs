use ports::{FileError, FileKind};
use std::path::Path;

pub(crate) fn ignore_text(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    match files.read_info(path).map(|info| info.kind) {
        Ok(FileKind::Folder) => return Ok(None),
        Ok(FileKind::File) => {}
        Ok(FileKind::Link | FileKind::Other) => return Err("not a regular file".to_string()),
        Err(FileError::NotFound | FileError::NotAFolder) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    }
    match files.read_bytes(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(FileError::NotFound) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}
