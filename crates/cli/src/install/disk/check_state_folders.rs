//! `check_state_folders`: refuses a link or a non-folder on the way from the home folder to the state folder, and
//! keeps what it found for the later looks.
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the zone integration target
//! `tests/install` (state_folders.rs) proves it on a temporary home folder. Its decision is `first_refused_folder`,
//! which has its own unit tests.

use std::io;
use std::path::{Path, PathBuf};

use super::look_folder;
use crate::install::plan::{first_refused_folder, state_folders, FolderLook};

/// Looks at each folder of `state_dir` below `home` that is there, outermost first, with `look_folder`, so a link is
/// never followed, and refuses what `metadata_refusal` refuses as a folder: on Windows any reparse point, then a
/// symbolic link, then anything that is not a folder. The first refused folder is an `io::Error` of kind `Other`
/// whose text is `first_refused_folder`'s why, and nothing past it is looked at. Otherwise returns every folder of
/// `state_folders` with what its look found, `Absent` for those below the first not there, for
/// `recheck_state_folders`.
pub(crate) fn check_state_folders(home: &Path, state_dir: &Path) -> io::Result<Vec<(PathBuf, FolderLook)>> {
    let mut found: Vec<FolderLook> = Vec::new();
    let mut look = |folder: &Path| {
        let seen = look_folder(folder)?;
        found.push(seen);
        match seen {
            FolderLook::Absent => Err(io::Error::from(io::ErrorKind::NotFound)),
            FolderLook::Refused(what) => Ok(Some(what)),
            FolderLook::Folder(_) => Ok(None),
        }
    };
    if let Some(why) = first_refused_folder(home, state_dir, &mut look)? {
        return Err(io::Error::new(io::ErrorKind::Other, why));
    }
    let folders = state_folders(home, state_dir).into_iter().enumerate();
    Ok(folders
        .map(|(at, folder)| (folder.to_path_buf(), found.get(at).copied().unwrap_or(FolderLook::Absent)))
        .collect())
}
