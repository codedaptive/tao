use crate::EnginePorts;

use crate::checked_out::checked_out;
use crate::folder_files::folder_files;
use crate::git_stop::git_stop;
use crate::is_regular_file::is_regular_file;
use crate::repo_top::repo_top;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn source_files(folder: &Path, keep: fn(&Path) -> bool, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let top = repo_top(folder, ports)?;
    let vcs = ports.repo;
    let tracked = checked_out(vcs.tracked_entries(&top).map_err(|err| git_stop(err, ports))?);
    let untracked = vcs.untracked_entries(&top).map_err(|err| git_stop(err, ports))?;
    Ok(folder_files(&top, folder, &tracked, &untracked)
        .into_iter()
        .map(|path| PathBuf::from(path.as_str()))
        .filter(|path| keep(path))
        .filter(|path| is_regular_file(&top, &folder.join(path), ports.files))
        .collect())
}
