use ports::{FileKind, Files};
use std::path::{Path, PathBuf};

pub(crate) fn package_root(folder: &Path, top: &Path, files: &dyn Files) -> Option<PathBuf> {
    folder
        .ancestors()
        .take_while(|dir| dir.starts_with(top))
        .find(|dir| files.read_info(&dir.join("Package.swift")).is_ok_and(|info| info.kind == FileKind::File))
        .map(Path::to_path_buf)
}
