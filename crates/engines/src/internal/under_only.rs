//! `under_only`: a flow's file list cut to the paths a check is given.

use crate::covers::covers;
use crate::types::Stop;
use rules::{RelPath, NO_FILE_UNDER_PATHS_WHY};
use std::path::PathBuf;

/// `files` (relative to the rule file's folder) cut to those some entry of `only` `covers`, each path read with '/'
/// separators, in their order; for an engine whose flow hands it a file list (`Narrow::Flow`). `only` empty gives
/// `files` unchanged. A non-empty list cut to nothing is `Stop::NoFiles` with `NO_FILE_UNDER_PATHS_WHY`: none of the
/// engine's files lies under the paths, so nothing runs.
pub(crate) fn under_only(files: Vec<PathBuf>, only: &[RelPath]) -> Result<Vec<PathBuf>, Stop> {
    if only.is_empty() || files.is_empty() {
        return Ok(files);
    }
    let under = |file: &PathBuf| only.iter().any(|entry| covers(entry, &RelPath::new(&file.to_string_lossy())));
    let cut: Vec<PathBuf> = files.into_iter().filter(under).collect();
    if cut.is_empty() {
        return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
    }
    Ok(cut)
}
