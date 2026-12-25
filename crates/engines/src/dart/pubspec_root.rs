use crate::root_holding::root_holding;
use crate::types::Stop;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn pubspec_root(folder: &Path, top: &Path, files: &dyn Files) -> Result<Option<PathBuf>, Stop> {
    root_holding(folder, Some(top), "pubspec.yaml", files)
}
