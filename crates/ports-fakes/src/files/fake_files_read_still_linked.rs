use super::{FakeFiles, FilesOp};
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn read_still_linked_in(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        let bytes = self.read_no_follow(folder, path)?;
        let opened = self.identity_of(&self.link_check_path(path)?);
        let op = FilesOp::ReadStillLinked;
        let n = self.calls.borrow().get(&op).copied().unwrap_or_default();
        self.apply_changes(op, n);
        self.applied.set(Some((op, n)));
        if self.link_count_for_identity(opened) == 0 {
            return Err(FileError::Changed);
        }
        Ok(bytes)
    }
}
