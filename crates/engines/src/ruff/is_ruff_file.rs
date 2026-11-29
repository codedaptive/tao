//! `is_ruff_file`: whether a file is one ruff checks when it walks a folder.

use std::path::Path;

/// The extensions of the files ruff checks by default.
const RUFF_EXTENSIONS: [&str; 3] = ["py", "pyi", "ipynb"];

/// True when `path`'s extension is exactly `py`, `pyi` or `ipynb`, or its file name is exactly `pyproject.toml` at any
/// depth: ruff 0.17.4's default file set, as `ruff check --show-files` lists it in a folder holding each.
pub(crate) fn is_ruff_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| RUFF_EXTENSIONS.iter().any(|ruff| ext == *ruff))
        || path.file_name().is_some_and(|name| name == "pyproject.toml")
}
