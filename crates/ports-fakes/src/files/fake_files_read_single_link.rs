use super::FakeFiles;
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn read_single_link_in(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        let bytes = self.read_no_follow(folder, path)?;
        if self.link_count_at(path)? > 1 {
            return Err(FileError::HardLinked);
        }
        Ok(bytes)
    }
}
