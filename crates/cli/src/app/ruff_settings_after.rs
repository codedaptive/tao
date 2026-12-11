use super::ruff_settings_names::RUFF_SETTINGS_NAMES;
use super::ruff_settings_there::ruff_settings_there;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_settings_after(
    found: &Path,
    top: &Path,
    read: &dyn Fn(&Path) -> Result<Option<Vec<u8>>, String>,
) -> Vec<PathBuf> {
    let Some(dir) = found.parent().filter(|dir| dir.starts_with(top)) else { return Vec::new() };
    let name = found.file_name().and_then(|name| name.to_str());
    let later = RUFF_SETTINGS_NAMES.iter().skip_while(|each| Some(**each) != name).skip(1);
    let above = dir.ancestors().skip(1).take_while(|folder| folder.starts_with(top));
    let files: Vec<PathBuf> = later
        .map(|each| dir.join(each))
        .chain(above.flat_map(|folder| RUFF_SETTINGS_NAMES.iter().map(move |each| folder.join(each))))
        .collect();
    ruff_settings_there(&files, read)
}
