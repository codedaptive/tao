use std::path::{Path, PathBuf};

pub(crate) fn folder_from_top(top: &Path, folder: &Path) -> Option<PathBuf> {
    folder.strip_prefix(top).ok().map(Path::to_path_buf)
}
