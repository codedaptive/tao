//! `is_kotlin_source`: whether a file is a Kotlin source detekt checks.

use std::path::Path;

/// True when `path`'s extension is exactly `kt` or `kts`.
pub(crate) fn is_kotlin_source(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "kt" || ext == "kts")
}
