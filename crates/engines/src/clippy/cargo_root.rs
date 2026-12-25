use super::cargo_root_with;
use crate::is_file_at::is_file_at;
use ports::Files;
use std::path::{Path, PathBuf};

pub fn cargo_root(folder: &Path, files: &dyn Files) -> Option<PathBuf> {
    cargo_root_with(folder, |p| is_file_at(files, p).unwrap_or(false)).map(Path::to_path_buf)
}
