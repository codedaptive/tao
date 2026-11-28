//! `is_python_source`: whether a file is a Python source: one mypy is given, and one ruff, pylint and vulture check.

use std::path::Path;

/// True when `path`'s extension is exactly `py` or `pyi`.
pub(crate) fn is_python_source(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "py" || ext == "pyi")
}
