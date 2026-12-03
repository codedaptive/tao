//! `slash_joined`: a path's components joined with '/'.

use std::path::Path;

/// `path`'s components joined with '/', the form ccvcslib and finding paths use; None when a component is not UTF-8.
pub(crate) fn slash_joined(path: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = path.components().map(|component| component.as_os_str().to_str()).collect();
    parts.map(|parts| parts.join("/"))
}
