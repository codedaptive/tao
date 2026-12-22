use super::RelPath;
use std::path::Path;

impl RelPath {
    pub fn from_path(path: &Path) -> RelPath {
        RelPath::new(&path.to_string_lossy())
    }
}
