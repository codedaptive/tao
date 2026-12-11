use super::ruff_table_or_unreadable::ruff_table_or_unreadable;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_settings_there(
    files: &[PathBuf],
    read: &dyn Fn(&Path) -> Result<Option<Vec<u8>>, String>,
) -> Vec<PathBuf> {
    files
        .iter()
        .filter(|file| match read(file) {
            Err(_) => true,
            Ok(None) => false,
            Ok(Some(bytes)) => !file.ends_with("pyproject.toml") || ruff_table_or_unreadable(&bytes),
        })
        .cloned()
        .collect()
}
