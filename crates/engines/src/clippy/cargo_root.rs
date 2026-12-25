use crate::root_holding::root_holding;
use crate::types::Stop;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn cargo_root(folder: &Path, files: &dyn Files) -> Result<Option<PathBuf>, Stop> {
    root_holding(folder, None, "Cargo.toml", files)
}
