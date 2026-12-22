use crate::outside_repository::outside_repository;
use crate::repo_top::repo_top;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn repo_top_or_none(folder: &Path) -> Result<Option<PathBuf>, Stop> {
    match repo_top(folder) {
        Ok(top) => Ok(Some(top)),
        Err(stop) => outside_repository(stop, folder, &|path| path.symlink_metadata().is_ok()).map(|()| None),
    }
}
