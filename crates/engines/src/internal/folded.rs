use std::path::{Component, Path, PathBuf};

pub(crate) fn folded(path: &Path) -> PathBuf {
    let mut key = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => continue,
            Component::ParentDir if key.file_name().is_some() => {
                key.pop();
            }
            Component::ParentDir if key.has_root() => continue,
            _ => key.push(component),
        }
    }
    key
}
