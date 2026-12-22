use crate::remove_base_copy::remove_base_copy;
use ports::Files;
use std::path::PathBuf;

pub(crate) struct BaseCopyGuard<'a> {
    pub(crate) links: Vec<PathBuf>,
    pub(crate) copy: Option<PathBuf>,
    pub(crate) files: &'a dyn Files,
}

impl Drop for BaseCopyGuard<'_> {
    fn drop(&mut self) {
        if let Some(copy) = self.copy.as_deref().filter(|copy| self.files.read_link_info(copy).is_ok()) {
            if let Err(message) = remove_base_copy(copy, &self.links, self.files) {
                eprintln!("{message}");
            }
        }
    }
}
