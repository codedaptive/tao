use super::case_rel_path::case_rel_path;
use crate::joined_parts::joined_parts;
use std::path::{Path, PathBuf};

pub(crate) fn case_path(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let parts = case_rel_path(name)?;
    Ok(joined_parts(folder, &parts))
}
