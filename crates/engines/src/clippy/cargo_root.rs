use super::cargo_root_with;
use ports::{FileKind, Files};
use std::path::{Path, PathBuf};

pub fn cargo_root(folder: &Path, files: &dyn Files) -> Option<PathBuf> {
    cargo_root_with(folder, |p| files.read_info(p).is_ok_and(|info| info.kind == FileKind::File))
        .map(Path::to_path_buf)
}
