//! `first_refused_folder`: the first folder on the way from the home folder to the state folder that is refused.

use std::io;
use std::path::Path;

use super::{refused_folder_why, state_folders};

/// Looks at each folder of `state_dir` strictly below `home`, outermost first (for `InstallPaths::under`: `.local`,
/// `.local/state`, `.local/state/cctao`), with `look`, which says why a folder is refused or None when it is fine.
/// The walk stops at the first folder `look` finds not there (`NotFound`): nothing below it is there to refuse.
/// Returns the why `<folder> <what>, not a folder cctao keeps its install record under` for the first refused folder,
/// with nothing looked at past it; None when none is; any other error from `look` as it is.
pub(crate) fn first_refused_folder(
    home: &Path,
    state_dir: &Path,
    look: &mut dyn FnMut(&Path) -> io::Result<Option<&'static str>>,
) -> io::Result<Option<String>> {
    for folder in state_folders(home, state_dir) {
        match look(folder) {
            Ok(None) => {}
            Ok(Some(what)) => return Ok(Some(refused_folder_why(folder, what))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}
