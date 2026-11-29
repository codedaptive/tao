//! `is_vulture_file`: whether a file is one vulture checks when it walks a folder.

use std::path::Path;

/// True when `path`'s extension is exactly `py`: vulture 2.16 analyzes the `*.py` files of a folder it is given
/// (`vulture --help`), so a stub or a notebook is not checked.
pub(crate) fn is_vulture_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "py")
}
