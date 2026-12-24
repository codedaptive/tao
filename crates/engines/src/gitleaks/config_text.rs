use ports::FileError;
use std::path::Path;

pub(crate) fn config_text(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    match files.read_bytes(path) {
        Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| FileError::NotText.to_string()),
        Err(FileError::NotFound) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}
