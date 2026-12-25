use crate::checked_out::checked_out;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

mod asked_once;
mod untracked_listed;
#[cfg(test)]
mod untracked_listed_tests;
#[cfg(test)]
mod asked_once_tests;
pub(crate) use untracked_listed::untracked_listed;

pub(crate) fn git_listing(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let mut listed = asked_once::asked_once(&ports.memo.listed, top, || {
        ports.repo.tracked_entries(top).map(checked_out).map_err(|err| git_stop(err, ports))
    })?;
    listed.extend(untracked_listed(top, ports)?);
    Ok(listed)
}
