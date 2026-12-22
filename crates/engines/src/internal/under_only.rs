//! `under_only`: a flow's file list cut to the paths a check is given.

use crate::covers::covers;
use crate::types::Stop;
use rules::{RelPath, NO_FILE_UNDER_PATHS_WHY};
use std::path::PathBuf;

pub(crate) fn under_only(files: Vec<PathBuf>, only: &[RelPath]) -> Result<Vec<PathBuf>, Stop> {
    if only.is_empty() || files.is_empty() {
        return Ok(files);
    }
    let under = |file: &PathBuf| only.iter().any(|entry| covers(entry, &RelPath::from_path(file)));
    let cut: Vec<PathBuf> = files.into_iter().filter(under).collect();
    if cut.is_empty() {
        return Err(Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.to_string() });
    }
    Ok(cut)
}
