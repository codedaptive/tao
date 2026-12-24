use ports::FileError;
use std::path::Path;

pub(crate) fn config_text(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    match files.read_bytes(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(FileError::NotFound) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}
