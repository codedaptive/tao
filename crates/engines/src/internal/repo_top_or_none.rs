use crate::repo_top::repo_top;
use crate::stop_unless_outside_repository::stop_unless_outside_repository;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

pub(crate) fn repo_top_or_none(folder: &Path, ports: EnginePorts<'_>) -> Result<Option<PathBuf>, Stop> {
    match repo_top(folder, ports) {
        Ok(top) => Ok(Some(top)),
        Err(stop) => {
            stop_unless_outside_repository(stop, folder, &|path| ports.files.read_link_info(path).is_ok()).map(|()| None)
        }
    }
}
