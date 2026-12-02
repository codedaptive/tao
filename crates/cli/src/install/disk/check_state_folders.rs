//! `check_state_folders`: refuses a link or a non-folder on the way from the home folder to the state folder.
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the zone integration target
//! `tests/install` (state_folders.rs) proves it on a temporary home folder. Its decision is `first_refused_folder`,
//! which has its own unit tests.

use std::fs;
use std::io;
use std::path::Path;

use crate::install::plan::first_refused_folder;
use crate::metadata_refusal::metadata_refusal;

/// Looks at each folder of `state_dir` below `home` that is there, outermost first, with `fs::symlink_metadata`, so a
/// link is never followed, and refuses what `metadata_refusal` refuses as a folder: on Windows any reparse point, then
/// a symbolic link, then anything that is not a folder. The first refused folder is an `io::Error` of kind `Other`
/// whose text is `first_refused_folder`'s why, and nothing past it is looked at.
pub(crate) fn check_state_folders(home: &Path, state_dir: &Path) -> io::Result<()> {
    let mut look = |folder: &Path| fs::symlink_metadata(folder).map(|meta| metadata_refusal(&meta, true));
    match first_refused_folder(home, state_dir, &mut look)? {
        Some(why) => Err(io::Error::new(io::ErrorKind::Other, why)),
        None => Ok(()),
    }
}
