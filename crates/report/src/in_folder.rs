//! `in_folder`: a path from the repository top made relative to the rule file's folder, as a finding's path is.

use crate::{path_from_top, slash_joined};
use std::path::Path;

/// `path`, relative to the repository top, made relative to `folder` as a finding's path is ('/'-joined); None when it
/// lies outside `folder` or is not UTF-8.
pub(crate) fn in_folder(folder: &Path, path: &Path) -> Option<String> {
    slash_joined(path.strip_prefix(path_from_top(folder, "")).ok()?)
}
