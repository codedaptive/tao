use super::FakeFiles;
use ports::FileError;
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn link_check_path(&self, path: &Path) -> Result<PathBuf, FileError> {
        let path = self.walk(path, false)?;
        if self.fifos.borrow().contains(&path) {
            return Err(FileError::NotAFile);
        }
        Ok(path)
    }
}
