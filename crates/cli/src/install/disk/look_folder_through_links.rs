use super::look_folder::{identity, look_folder};
use crate::install::plan::FolderLook;
use crate::look_why::LookWhy;
use std::io;
use std::path::Path;

pub(crate) fn look_folder_through_links(folder: &Path) -> io::Result<FolderLook> {
    let seen = look_folder(folder)?;
    if !matches!(seen, FolderLook::Refused(LookWhy::SymbolicLink | LookWhy::ReparsePoint)) {
        return Ok(seen);
    }
    match std::fs::metadata(folder) {
        Ok(meta) if meta.is_dir() => Ok(FolderLook::Folder(identity(&meta))),
        Ok(_) => Ok(FolderLook::Refused(LookWhy::NotAFolder)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(FolderLook::Refused(LookWhy::ReachesNothing)),
        Err(e) => Err(e),
    }
}
