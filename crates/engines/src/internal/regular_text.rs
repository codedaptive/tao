use crate::is_file_at::is_file_at;
use ports::Files;
use std::path::Path;

pub(crate) fn regular_text(path: &Path, files: &dyn Files) -> Option<String> {
    if !is_file_at(files, path).unwrap_or(false) {
        return None;
    }
    Some(String::from_utf8_lossy(&files.read_bytes(path).ok()?).into_owned())
}
