use ports::FileError;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

pub(crate) fn checked_path<'a>(folder: &Path, path: &'a Path) -> Result<(PathBuf, Vec<&'a OsStr>), FileError> {
    if !folder.is_absolute() || !path.starts_with(folder) {
        return Err(FileError::Outside);
    }
    let mut root = PathBuf::new();
    let mut names = Vec::new();
    for part in path.components() {
        match part {
            Component::Prefix(_) | Component::RootDir => root.push(part),
            Component::Normal(name) => names.push(name),
            _ => return Err(FileError::Outside),
        }
    }
    Ok((root, names))
}
