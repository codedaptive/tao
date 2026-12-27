use super::file_error_why::file_error_why;
use super::settings_file_at::settings_file_at;
use ports::Files;
use std::path::Path;

pub(crate) fn settings_bytes_at(files: &dyn Files, file: &Path) -> Result<Option<Vec<u8>>, String> {
    match settings_file_at(files, file) {
        Ok(false) => Ok(None),
        Ok(true) => files.read_bytes(file).map(Some).map_err(|e| file_error_why(&e)),
        Err(e) => Err(file_error_why(&e)),
    }
}
