use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn remove_one(&self, path: &Path) -> Result<(), FileError> {
        let path = self.entry_path(path)?;
        let mut tree = self.tree.borrow_mut();
        if tree.get(&path).ok_or(FileError::NotFound)? == &ScenarioEntry::Folder
            && tree.keys().any(|child| child.parent() == Some(path.as_path()))
        {
            return Err(FileError::Other("folder not empty".into()));
        }
        tree.remove(&path);
        Ok(())
    }
}
