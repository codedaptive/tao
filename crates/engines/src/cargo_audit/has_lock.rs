use super::CARGO_LOCK;
use ports::{FileKind, Files};
use std::path::Path;

pub(crate) fn has_lock(folder: &Path, files: &dyn Files) -> bool {
    files.read_link_info(&folder.join(CARGO_LOCK)).is_ok_and(|info| info.kind == FileKind::File)
}
