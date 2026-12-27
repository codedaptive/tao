use super::imports_folders::IMPORTS_FOLDERS;
use std::path::Path;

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
