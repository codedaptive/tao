use crate::checked_out::checked_out;
use crate::folder_files::folder_files;
use crate::git_stop::git_stop;
use crate::repo_top_or_none::repo_top_or_none;
use crate::types::Stop;
use ccvcslib::{GitVcs, Vcs};
use rules::RelPath;
use std::path::{Path, PathBuf};

pub(crate) fn listed_in_folder(folder: &Path) -> Result<Option<(PathBuf, Vec<RelPath>)>, Stop> {
    let Some(top) = repo_top_or_none(folder)? else { return Ok(None) };
    let vcs = GitVcs::default();
    let failed = |err| git_stop(err, procio::which);
    let tracked = checked_out(vcs.tracked_entries(&top).map_err(failed)?);
    let untracked = vcs.untracked_entries(&top).map_err(failed)?;
    let entries = folder_files(&top, folder, &tracked, &untracked);
    Ok(Some((top, entries)))
}
