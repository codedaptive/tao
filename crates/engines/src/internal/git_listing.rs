use crate::checked_out::checked_out;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

pub(crate) fn git_listing(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    listing_from_git(top, ports)
}

fn listing_from_git(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let mut listed = checked_out(ports.repo.tracked_entries(top).map_err(|err| git_stop(err, ports))?);
    listed.extend(ports.repo.untracked_entries(top).map_err(|err| git_stop(err, ports))?);
    Ok(listed)
}
