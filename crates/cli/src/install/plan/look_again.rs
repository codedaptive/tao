use std::path::Path;

use super::{refused_folder_why, FolderLook};

pub(crate) fn look_again(folder: &Path, then: FolderLook, now: FolderLook) -> Result<FolderLook, String> {
    match (then, now) {
        (_, FolderLook::Refused(what)) => Err(refused_folder_why(folder, what)),
        (FolderLook::Absent, now) => Ok(now),
        (FolderLook::Folder(was), FolderLook::Folder(is)) if was == is => Ok(now),
        _ => Err(format!(
            "{} changed while cctao was using it, not a folder cctao keeps its install record under",
            folder.display()
        )),
    }
}
