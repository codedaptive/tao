use std::path::{Component, Path, PathBuf};

pub(crate) fn path_from_top(folder: &Path, path: &str) -> PathBuf {
    folder
        .components()
        .chain(Path::new(path).components())
        .filter(|component| *component != Component::CurDir)
        .collect()
}
