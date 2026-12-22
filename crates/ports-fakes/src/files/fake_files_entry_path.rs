use super::FakeFiles;
use ports::{FileError, Files};
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn entry_path(&self, path: &Path) -> Result<PathBuf, FileError> {
        if self.unreadable_above(path).is_some() {
            return Err(FileError::Other("permission denied".into()));
        }
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Ok(self.resolve_dir(parent)?.join(name)),
            _ => self.walk(path, true),
        }
    }
}
