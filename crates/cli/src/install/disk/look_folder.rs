use std::fs;
use std::io;
use std::path::Path;

use crate::install::plan::FolderLook;
use crate::metadata_refusal::metadata_refusal;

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

#[cfg(unix)]
pub(super) fn identity(meta: &fs::Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Some((meta.dev(), meta.ino()))
}

#[cfg(not(unix))]
pub(super) fn identity(_meta: &fs::Metadata) -> Option<(u64, u64)> {
    None
}
