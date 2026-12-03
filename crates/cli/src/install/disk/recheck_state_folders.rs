//! `recheck_state_folders`: looks at the state folders again before cctao uses them (SPEC-cli WO-cli-4, "And again
//! at each use").
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the zone integration target
//! `tests/install` (state_folders.rs, the state_race cases) proves it on a temporary home folder. Its decision is
//! `look_again`, which has its own unit tests.
//!
//! What is left (SPEC-cli WO-cli-4, "What is left"): each look opens the folder by its path, as std does, so a folder
//! swapped and swapped back between two looks is not caught. Off unix there is no folder identity, so a later look
//! catches a reparse point, a non-folder or a folder now gone, but not a swap to another folder.

use std::io;
use std::path::PathBuf;

use super::look_folder;
use crate::install::plan::{look_again, FolderLook};

/// Looks at each folder of `looked` again, outermost first, with `look_folder`, and weighs it against the look kept
/// for it with `look_again`. A kept folder stays; a folder made since an absent look has its identity kept from
/// now. The first folder `look_again` refuses is an `io::Error` of kind `Other` whose text is its why, and nothing
/// past it is looked at; an error reading a folder is returned as it is.
pub(crate) fn recheck_state_folders(looked: &mut [(PathBuf, FolderLook)]) -> io::Result<()> {
    for (folder, kept) in looked.iter_mut() {
        let now = look_folder(folder)?;
        *kept = look_again(folder, *kept, now).map_err(|why| io::Error::new(io::ErrorKind::Other, why))?;
    }
    Ok(())
}
