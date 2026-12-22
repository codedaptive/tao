use super::case_rel_path::case_rel_path;
use program_path::joined_parts;
use std::path::{Path, PathBuf};

pub(crate) fn case_path(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let parts = case_rel_path(name)?;
    Ok(joined_parts(folder, &parts))
}
