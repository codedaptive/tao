use super::ruff_settings_file_in;
use std::path::{Path, PathBuf};

pub fn ruff_settings_file(folder: &Path, top: &Path) -> Option<PathBuf> {
    ruff_settings_file_in(folder, top, &|path| std::fs::read_to_string(path))
}
