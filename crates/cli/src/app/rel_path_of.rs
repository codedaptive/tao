use rules::RelPath;
use std::path::Path;

pub(crate) fn rel_path_of(path: &Path) -> RelPath {
    RelPath::new(&path.to_string_lossy())
}
