use ports::{FileError, Files};
use std::path::{Path, PathBuf};

pub(crate) fn nearest_sgconfig(folder: &Path, files: &dyn Files) -> Option<PathBuf> {
    let top = files.resolve_dir(folder).unwrap_or_else(|_| folder.to_path_buf());
    for dir in top.ancestors() {
        for name in ["sgconfig.yml", "sgconfig.yaml"] {
            let path = dir.join(name);
            if !matches!(files.read_link_info(&path), Err(FileError::NotFound)) {
                return Some(path);
            }
        }
    }
    None
}
