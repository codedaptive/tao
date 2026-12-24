use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn bytes_at(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        match self.tree.borrow().get(path) {
            Some(ScenarioEntry::File(bytes)) if !self.fifos.borrow().contains(path) => Ok(bytes.clone()),
            Some(_) => Err(FileError::NotAFile),
            None => Err(FileError::NotFound),
        }
    }
}
