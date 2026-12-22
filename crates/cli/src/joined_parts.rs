use std::path::{Path, PathBuf};

pub(crate) fn joined_parts(base: &Path, slashed: &str) -> PathBuf {
    let mut path = base.to_path_buf();
    path.extend(slashed.split('/').filter(|part| !part.is_empty()));
    path
}
