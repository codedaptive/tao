use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn remove_one(&self, path: &Path) -> Result<(), FileError> {
        let key = self.entry_path(path)?;
        let mut tree = self.tree.borrow_mut();
        let folder = tree.get(&key).ok_or(FileError::NotFound)? == &ScenarioEntry::Folder;
        if !folder && program_path::folder_marked(path) {
            return Err(FileError::NotAFolder);
        }
        if folder && tree.keys().any(|child| child.parent() == Some(key.as_path())) {
            return Err(FileError::Other("folder not empty".into()));
        }
        tree.remove(&key);
        self.forget_entry(&key);
        self.nodes.borrow_mut().remove(&key);
        Ok(())
    }
}
