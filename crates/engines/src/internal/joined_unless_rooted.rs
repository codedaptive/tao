use program_path::joined_parts;
use std::path::{Component, Path, PathBuf};

pub(crate) fn joined_unless_rooted(base: &Path, slashed: &str) -> PathBuf {
    if matches!(Path::new(slashed).components().next(), Some(Component::Prefix(_) | Component::RootDir)) {
        return base.join(slashed);
    }
    joined_parts(base, slashed)
}
