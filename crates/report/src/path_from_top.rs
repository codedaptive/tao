//! `path_from_top`: a finding's path re-rooted from the rule file's folder to the repository top.

use std::path::{Component, Path, PathBuf};

/// `folder` joined with `path` (a finding's path, relative to `folder`), every "." component dropped, so the result
/// compares equal to a path ccvcslib gives relative to the top (`Path::new(".").join("src/a.rs")` keeps its "./" and
/// would not). `folder` is relative to the repository top; "" and "." both mean the top.
pub(crate) fn path_from_top(folder: &Path, path: &str) -> PathBuf {
    folder
        .components()
        .chain(Path::new(path).components())
        .filter(|component| *component != Component::CurDir)
        .collect()
}
