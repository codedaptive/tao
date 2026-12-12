use crate::ruff::ruff_table;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const NAMES: [&str; 3] = [".ruff.toml", "ruff.toml", "pyproject.toml"];

pub(crate) fn ruff_settings_file_in(
    folder: &Path,
    top: &Path,
    read: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Option<PathBuf> {
    let under = folder.starts_with(top);
    for dir in folder.ancestors() {
        let found = NAMES.iter().map(|name| dir.join(name)).find(|path| {
            match read(path) {
                Ok(text) => !path.ends_with("pyproject.toml") || matches!(ruff_table(&text, true), Ok(Some(_))),
                Err(error) => !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::IsADirectory),
            }
        });
        if found.is_some() || !under || dir == top {
            return found;
        }
    }
    None
}
