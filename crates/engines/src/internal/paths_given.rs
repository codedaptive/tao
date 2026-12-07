//! `paths_given`: the `only` entries a check's engines that narrow are given.

use crate::covers::covers;
use rules::RelPath;

/// `only`, in its order, cut to the entries that `covers` at least one file of `files` (the folder's listing: tracked,
/// and untracked but not ignored), so a deleted or ignored path never reaches an engine; with no listing, `only` as
/// given.
pub(crate) fn paths_given(only: &[RelPath], files: Option<&[RelPath]>) -> Vec<RelPath> {
    match files {
        Some(files) => only.iter().filter(|entry| files.iter().any(|file| covers(entry, file))).cloned().collect(),
        None => only.to_vec(),
    }
}
