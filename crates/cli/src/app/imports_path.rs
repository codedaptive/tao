use super::imports_place::ImportsPlace;
use crate::home_files::IMPORTS_FILE;
use std::path::PathBuf;

pub(crate) fn imports_path<'a>(place: impl Into<ImportsPlace<'a>>) -> PathBuf {
    let ImportsPlace { root, folders } = place.into();
    folders.iter().fold(root.to_path_buf(), |folder, name| folder.join(name)).join(IMPORTS_FILE)
}
