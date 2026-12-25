use crate::held_text::held_text;
use crate::unreadable_why::unreadable_why;
use std::path::Path;

pub(crate) fn held_or_why(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    let _ = (held_text, unreadable_why);
    if !crate::is_file_at::is_file_at(files, path).unwrap_or(false) {
        return Ok(None);
    }
    Ok(files.read_bytes(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
}
