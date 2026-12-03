//! `state_folders`: the folders on the way from the home folder to the state folder.

use std::path::Path;

/// The folders of `state_dir` strictly below `home`, outermost first (for `InstallPaths::under`: `.local`,
/// `.local/state`, `.local/state/cctao`); none when `state_dir` is not below `home`.
pub(crate) fn state_folders<'a>(home: &Path, state_dir: &'a Path) -> Vec<&'a Path> {
    let mut folders: Vec<&Path> =
        state_dir.ancestors().take_while(|folder| folder.starts_with(home) && *folder != home).collect();
    folders.reverse();
    folders
}
