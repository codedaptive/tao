use std::io;
use std::path::{Path, PathBuf};

use crate::install::plan::{first_refused_folder, state_folders, FolderLook};

pub(crate) fn check_state_folders(
    home: &Path,
    state_dir: &Path,
    look: &dyn Fn(&Path) -> io::Result<FolderLook>,
) -> io::Result<Vec<(PathBuf, FolderLook)>> {
    let mut found: Vec<FolderLook> = Vec::new();
    let mut inspect = |folder: &Path| {
        let seen = look(folder)?;
        found.push(seen);
        match seen {
            FolderLook::Absent => Err(io::Error::from(io::ErrorKind::NotFound)),
            FolderLook::Refused(what) => Ok(Some(what)),
            FolderLook::Folder(_) => Ok(None),
        }
    };
    if let Some(why) = first_refused_folder(home, state_dir, &mut inspect)? {
        return Err(io::Error::new(io::ErrorKind::Other, why));
    }
    let folders = state_folders(home, state_dir).into_iter().enumerate();
    Ok(folders
        .map(|(at, folder)| (folder.to_path_buf(), found.get(at).copied().unwrap_or(FolderLook::Absent)))
        .collect())
}
