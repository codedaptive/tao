use crate::checked_out::checked_out;
use crate::folder_files::folder_files;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn listed_at(top: &Path, folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    let vcs = ports.repo;
    let failed = |err| git_stop(err, ports);
    let tracked = checked_out(vcs.tracked_entries(top).map_err(failed)?);
    let untracked = vcs.untracked_entries(top).map_err(failed)?;
    Ok(folder_files(top, folder, &tracked, &untracked))
}
