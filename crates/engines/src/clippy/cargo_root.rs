use super::cargo_root_with;
use std::path::{Path, PathBuf};

pub fn cargo_root(folder: &Path) -> Option<PathBuf> {
    cargo_root_with(folder, Path::is_file).map(Path::to_path_buf)
}
