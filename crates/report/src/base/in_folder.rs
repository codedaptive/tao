//! `in_folder`: a path from the repository top made relative to the rule file's folder, as a finding's path is.

use super::{path_from_top, slash_joined};
use std::path::Path;

pub(crate) fn in_folder(folder: &Path, path: &Path) -> Option<String> {
    slash_joined(path.strip_prefix(path_from_top(folder, "")).ok()?)
}
