use super::ruff_settings_file_in;
use ports::Files;
use std::path::{Path, PathBuf};

pub fn ruff_settings_file(folder: &Path, top: &Path, files: &dyn Files) -> Option<PathBuf> {
    ruff_settings_file_in(folder, top, &|path| files.read_text(path))
}
