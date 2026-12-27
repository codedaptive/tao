use super::absolute_home::absolute_home;
use crate::{Home, ImportMode, UsageError};
use std::path::PathBuf;

pub(crate) fn import_home(mode: ImportMode, home: Home) -> Result<Option<PathBuf>, UsageError> {
    match absolute_home(home) {
        Err(_) if mode == ImportMode::DryRun => Ok(None),
        result => result,
    }
}
