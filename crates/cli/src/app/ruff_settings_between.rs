use super::ruff_settings_names::RUFF_SETTINGS_NAMES;
use super::ruff_settings_there::ruff_settings_there;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_settings_between(
    rules_folder: &Path,
    settings_folder: &Path,
    read: &dyn Fn(&Path) -> Result<Option<Vec<u8>>, String>,
) -> Vec<PathBuf> {
    if rules_folder == settings_folder || !rules_folder.starts_with(settings_folder) {
        return Vec::new();
    }
    let files: Vec<PathBuf> = rules_folder
        .ancestors()
        .take_while(|folder| *folder != settings_folder)
        .flat_map(|folder| RUFF_SETTINGS_NAMES.iter().map(move |name| folder.join(name)))
        .collect();
    ruff_settings_there(&files, read)
}
