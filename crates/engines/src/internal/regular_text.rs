use ports::{FileKind, Files};
use std::path::Path;

pub(crate) fn regular_text(path: &Path, files: &dyn Files) -> Option<String> {
    if files.read_info(path).ok()?.kind != FileKind::File {
        return None;
    }
    Some(String::from_utf8_lossy(&files.read_bytes(path).ok()?).into_owned())
}
