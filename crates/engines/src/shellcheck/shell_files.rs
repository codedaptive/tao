use crate::EnginePorts;

use super::shell_files_with;
use crate::checked_out::checked_out;
use crate::git_stop::git_stop;
use crate::is_regular_file::is_regular_file;
use crate::repo_top::repo_top;
use crate::types::Stop;
use std::path::{Path, PathBuf};

const HEAD_BYTES: u64 = 257;

pub(crate) fn shell_files(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let top = repo_top(folder, ports)?;
    let vcs = ports.repo;
    let mut listed = checked_out(vcs.tracked_entries(&top).map_err(|err| git_stop(err, ports))?);
    listed.extend(vcs.untracked_entries(&top).map_err(|err| git_stop(err, ports))?);
    Ok(shell_files_with(folder, &top, &listed, &|full: &Path| is_regular_file(&top, full, ports.files), &|path| ports.files.read_head(path, HEAD_BYTES)))
}
