use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn remove_temp_dir_in(&self, dir: &Path) -> Result<(), FileError> {
        if self.unreadable_above(dir).is_some() || self.folder_unreadable(dir) {
            return Err(Self::permission_denied());
        }
        let mut tree = self.tree.borrow_mut();
        match tree.get(dir) {
            Some(ScenarioEntry::Folder) => tree.retain(|path, _| !path.starts_with(dir)),
            Some(_) => return Err(FileError::NotAFolder),
            None => return Err(FileError::NotFound),
        }
        self.forget_entry(dir);
        self.nodes.borrow_mut().retain(|path, _| !path.starts_with(dir));
        Ok(())
    }
}
