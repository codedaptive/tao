use crate::is_file_at::is_file_at;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn package_root(folder: &Path, top: &Path, files: &dyn Files) -> Option<PathBuf> {
    folder
        .ancestors()
        .take_while(|dir| dir.starts_with(top))
        .find(|dir| is_file_at(files, &dir.join("Package.swift")).unwrap_or(false))
        .map(Path::to_path_buf)
}
