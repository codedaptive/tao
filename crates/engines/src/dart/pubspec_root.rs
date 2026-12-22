use ports::{FileKind, Files};
use std::path::{Path, PathBuf};

pub(crate) fn pubspec_root(folder: &Path, top: &Path, files: &dyn Files) -> Option<PathBuf> {
    folder
        .ancestors()
        .take_while(|dir| dir.starts_with(top))
        .find(|dir| files.read_info(&dir.join("pubspec.yaml")).is_ok_and(|i| i.kind == FileKind::File))
        .map(Path::to_path_buf)
}
