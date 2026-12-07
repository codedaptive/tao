//! `folder_under_home`: a folder under the home folder, each folder on its path looked at as cctao's writes look.
//! No sibling unit test: it reads the disk; integration/read_under_home_tests.rs and the bound's zone integration tests in
//! app/integration/state_bound_tests.rs cover it.

use std::fs;
use std::path::{Path, PathBuf};

use crate::metadata_refusal::metadata_refusal;

/// `<home>/<folders...>` when each of `folders`, each taken under the one before it and the first under the home
/// folder, is there and passes `metadata_refusal` as a folder (looked at with `symlink_metadata`, so a symbolic link,
/// and on Windows any reparse point, is refused). `None` when there is no home folder or it is empty, or a folder is
/// missing or refused. Nothing is created; the home folder itself is not looked at.
pub(crate) fn folder_under_home(home: Option<&Path>, folders: &[&str]) -> Option<PathBuf> {
    let mut folder = home.filter(|home| !home.as_os_str().is_empty())?.to_path_buf();
    for name in folders {
        folder.push(name);
        fs::symlink_metadata(&folder).ok().filter(|looked| metadata_refusal(looked, true).is_none())?;
    }
    Some(folder)
}
