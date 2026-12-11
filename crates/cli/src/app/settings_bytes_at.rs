use super::settings_file_at::settings_file_at;
use std::fs;
use std::path::Path;

pub(crate) fn settings_bytes_at(file: &Path) -> Result<Option<Vec<u8>>, String> {
    match settings_file_at(file) {
        Ok(false) => Ok(None),
        Ok(true) => fs::read(file).map(Some).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}
