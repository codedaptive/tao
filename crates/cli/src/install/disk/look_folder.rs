//! `look_folder`: one look at a state folder, keeping its identity.
//!
//! No sibling ZUT: it reads the disk, which a unit test may not (rule 11), so the zone integration target
//! `tests/install` (state_folders.rs) proves it on a temporary home folder.

use std::fs;
use std::io;
use std::path::Path;

use crate::install::plan::FolderLook;
use crate::metadata_refusal::metadata_refusal;

/// What `fs::symlink_metadata` finds at `folder`, so a link is never followed: `Absent` when it is not found;
/// `Refused` with `metadata_refusal`'s what when it may not be used as a folder; else `Folder` with its (device,
/// inode) on unix and None elsewhere. Any other error reading it is returned.
pub(crate) fn look_folder(folder: &Path) -> io::Result<FolderLook> {
    let meta = match fs::symlink_metadata(folder) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(FolderLook::Absent),
        Err(e) => return Err(e),
    };
    Ok(match metadata_refusal(&meta, true) {
        Some(what) => FolderLook::Refused(what),
        None => FolderLook::Folder(identity(&meta)),
    })
}

/// The folder's (device, inode).
#[cfg(unix)]
fn identity(meta: &fs::Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Some((meta.dev(), meta.ino()))
}

/// None: stable std gives no folder identity off unix.
#[cfg(not(unix))]
fn identity(_meta: &fs::Metadata) -> Option<(u64, u64)> {
    None
}
