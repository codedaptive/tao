//! `ensure_folder`: makes one folder under the home folder, or accepts it when it is a plain folder.
//! No sibling unit test: it writes the disk; integration/ensure_folder_tests.rs covers it.

use std::fs;
use std::io;
use std::path::Path;

use super::refusal;
use crate::metadata_refusal::metadata_refusal;

/// Makes `folder` when nothing is there; refuses what `metadata_refusal` refuses as a folder: on Windows any reparse
/// point (a junction included), a symbolic link, or anything that is not a folder. The look uses `symlink_metadata`,
/// so a link there is not followed. Its callers (`append` in `append_under_home`, `write_state_switch`) check the
/// folders above it one at a time, from the home folder down; the home folder itself is not looked at.
pub(super) fn ensure_folder(folder: &Path) -> io::Result<()> {
    match fs::symlink_metadata(folder) {
        Ok(looked) if metadata_refusal(&looked, true).is_none() => Ok(()),
        Ok(_) => Err(refusal(folder)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir(folder),
        Err(e) => Err(e),
    }
}
