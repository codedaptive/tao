use crate::rel_to_folder::rel_to_folder;
use rules::RelPath;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) fn folder_files(top: &Path, folder: &Path, tracked: &[PathBuf], untracked: &[PathBuf]) -> Vec<RelPath> {
    let mut seen = HashSet::new();
    tracked
        .iter()
        .chain(untracked)
        .filter(|path| !path.as_os_str().as_encoded_bytes().ends_with(b"/"))
        .filter_map(|path| rel_to_folder(top, folder, &path.to_string_lossy()))
        .filter(|path| seen.insert(path.clone()))
        .collect()
}
