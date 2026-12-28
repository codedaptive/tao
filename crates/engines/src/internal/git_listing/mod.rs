use crate::checked_out::checked_out;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

mod tracked_listed;
#[cfg(test)]
mod tracked_listed_tests;
pub(crate) use tracked_listed::tracked_listed;
mod untracked_listed;
#[cfg(test)]
mod untracked_listed_tests;
pub(crate) use untracked_listed::untracked_listed;

pub(crate) fn git_listing(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let mut listed = checked_out(tracked_listed(top, ports)?);
    listed.extend(untracked_listed(top, ports)?);
    Ok(listed)
}
