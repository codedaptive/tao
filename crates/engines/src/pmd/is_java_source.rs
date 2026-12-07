//! `is_java_source`: whether a file is a Java source PMD checks.

use std::path::Path;

/// True when `path`'s extension is exactly `java`.
pub(crate) fn is_java_source(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "java")
}
