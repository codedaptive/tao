use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn append_in(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        let look = self
            .refuse_marked_new(path)
            .and_then(|()| self.entry_path(path))
            .and_then(|path| self.append_identity(&path).map(|identity| (path, identity)));
        let n = self.calls.borrow().get(&FilesOp::Append).copied().unwrap_or_default();
        self.apply_changes(FilesOp::Append, n);
        self.applied.set(Some((FilesOp::Append, n)));
        let (path, looked) = look?;
        let Some(identity) = looked else {
            return self.insert_new(path, ScenarioEntry::File(bytes.to_vec()));
        };
        if self.append_identity(&path)?.ok_or(FileError::NotFound)? != identity {
            return Err(FileError::Changed);
        }
        self.append_to_links(&path, bytes);
        Ok(())
    }
}
