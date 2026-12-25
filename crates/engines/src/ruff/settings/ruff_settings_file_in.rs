use crate::config_missing::config_missing;
use crate::ruff::ruff_table;
use ports::FileError;
use std::path::{Path, PathBuf};

const NAMES: [&str; 3] = [".ruff.toml", "ruff.toml", "pyproject.toml"];

pub(crate) fn ruff_settings_file_in(
    folder: &Path,
    top: &Path,
    read: &dyn Fn(&Path) -> Result<String, FileError>,
) -> Option<PathBuf> {
    let under = folder.starts_with(top);
    for dir in folder.ancestors() {
        let found = NAMES.iter().map(|name| dir.join(name)).find(|path| {
            match read(path) {
                Ok(text) => !path.ends_with("pyproject.toml") || matches!(ruff_table(&text, true), Ok(Some(_))),
                Err(error) => !config_missing(&error),
            }
        });
        if found.is_some() || !under || dir == top {
            return found;
        }
    }
    None
}
