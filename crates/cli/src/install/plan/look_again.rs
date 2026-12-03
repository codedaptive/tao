//! `look_again`: whether a state folder is still the one an earlier look found (SPEC-cli WO-cli-4, "And again at
//! each use").

use std::path::Path;

use super::{refused_folder_why, FolderLook};

/// The look to keep for `folder`, from what an earlier look found (`then`) and what this one finds (`now`), or the
/// why it is refused. Refused now: the why with what was found. Not there before: whatever is there now is kept, so a
/// folder made since has its identity taken here. A folder before: the same folder (equal identity, None == None
/// where there is none) is kept; another folder, or none, is `changed while cctao was using it`. Refused before
/// (which a passed walk never gives) and not refused now is also changed.
pub(crate) fn look_again(folder: &Path, then: FolderLook, now: FolderLook) -> Result<FolderLook, String> {
    match (then, now) {
        (_, FolderLook::Refused(what)) => Err(refused_folder_why(folder, what)),
        (FolderLook::Absent, now) => Ok(now),
        (FolderLook::Folder(was), FolderLook::Folder(is)) if was == is => Ok(now),
        _ => Err(refused_folder_why(folder, "changed while cctao was using it")),
    }
}
