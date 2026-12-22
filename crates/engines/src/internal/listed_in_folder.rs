use crate::checked_out::checked_out;
use crate::folder_files::folder_files;
use crate::git_stop::git_stop;
use crate::repo_top::repo_top;
use crate::types::Stop;
use ccvcslib::{GitVcs, Vcs, VcsError};
use rules::RelPath;
use std::path::{Path, PathBuf};

pub(crate) fn listed_in_folder(folder: &Path) -> Result<Option<(PathBuf, Vec<RelPath>)>, Stop> {
    let vcs = GitVcs::default();
    let top = match repo_top(folder) {
        Ok(top) => top,
        Err(stop) => return match vcs.working_copy_root(folder) {
            Err(VcsError::NotAWorkingCopy) => Ok(None),
            _ => Err(stop),
        },
    };
    let failed = |err| git_stop(err, procio::which);
    let tracked = checked_out(vcs.tracked_entries(&top).map_err(failed)?);
    let untracked = vcs.untracked_entries(&top).map_err(failed)?;
    let entries = folder_files(&top, folder, &tracked, &untracked);
    Ok(Some((top, entries)))
}
