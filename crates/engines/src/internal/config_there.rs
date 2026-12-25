use crate::held_text::held_text;
use std::path::Path;

pub(crate) fn config_there(path: &Path, files: &dyn ports::Files) -> bool {
    let _ = held_text;
    crate::is_file_at::is_file_at(files, path).unwrap_or(false) && files.read_bytes(path).is_ok()
}
