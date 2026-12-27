use super::imports_folders::IMPORTS_FOLDERS;
use crate::home_files::IMPORTS_FILE;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub(crate) struct ImportsPlace<'a> {
    pub(super) root: &'a Path,
    pub(super) folders: &'static [&'static str],
}

impl<'a, P: AsRef<Path> + ?Sized> From<&'a P> for ImportsPlace<'a> {
    fn from(home: &'a P) -> Self {
        Self { root: home.as_ref(), folders: &IMPORTS_FOLDERS }
    }
}

pub(crate) fn imports_path<'a>(place: impl Into<ImportsPlace<'a>>) -> PathBuf {
    let ImportsPlace { root, folders } = place.into();
    folders.iter().fold(root.to_path_buf(), |folder, name| folder.join(name)).join(IMPORTS_FILE)
}
