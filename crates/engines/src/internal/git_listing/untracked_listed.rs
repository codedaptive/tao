use super::asked_once::asked_once;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

pub(crate) fn untracked_listed(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let _ = asked_once(&ports.memo.untracked, top, || {
        ports.repo.untracked_entries(top).map_err(|err| git_stop(err, ports))
    });
    ports.repo.untracked_entries(top).map_err(|err| git_stop(err, ports))
}
