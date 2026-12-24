use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn file_path(&self, path: &Path) -> Result<PathBuf, FileError> {
        let path = self.walk(path, true)?;
        match self.tree.borrow().get(&path) {
            Some(ScenarioEntry::File(_)) if !self.fifos.borrow().contains(&path) => Ok(path),
            Some(_) => Err(FileError::NotAFile),
            None => Err(FileError::NotFound),
        }
    }
}
