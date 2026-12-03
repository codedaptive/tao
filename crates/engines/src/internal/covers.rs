//! `covers`: whether a path is an entry or lies under it.

use rules::RelPath;

/// Whether `path` is `entry` itself or lies under it; `srcx/a.rs` is not under `src`.
pub(crate) fn covers(entry: &RelPath, path: &RelPath) -> bool {
    path.as_str().strip_prefix(entry.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
