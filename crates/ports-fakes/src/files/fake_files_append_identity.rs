use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn append_identity(&self, path: &Path) -> Result<Option<u64>, FileError> {
        if self.fifos.borrow().contains(path) {
            return Err(FileError::NotAFile);
        }
        match self.tree.borrow().get(path) {
            Some(ScenarioEntry::Folder) => Err(FileError::NotAFile),
            Some(ScenarioEntry::Link(_)) => Err(FileError::Link),
            Some(ScenarioEntry::File(_)) => Ok(Some(self.identity_of(path))),
            None => Ok(None),
        }
    }
}
