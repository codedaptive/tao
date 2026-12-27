use super::ruff_settings_names::RUFF_SETTINGS_NAMES;
use ports::FileError;
use std::path::Path;

pub(super) fn ruff_files_there(
    folder: Option<&Path>,
    is_settings: &dyn Fn(&Path) -> Result<bool, FileError>,
) -> Vec<String> {
    let Some(folder) = folder else { return Vec::new() };
    RUFF_SETTINGS_NAMES
        .iter()
        .filter(|name| **name != "pyproject.toml")
        .map(|name| folder.join(name))
        .filter(|file| is_settings(file).unwrap_or(false))
        .map(|file| file.to_string_lossy().into_owned())
        .collect()
}
