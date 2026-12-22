use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, FileInfo, FileKind, Files};
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn entry_path(&self, path: &Path) -> Result<PathBuf, FileError> {
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Ok(self.resolve_dir(parent)?.join(name)),
            _ => self.walk(path, true),
        }
    }

    pub(super) fn info(&self, path: &Path, follow: bool) -> Result<FileInfo, FileError> {
        let path = if follow { self.walk(path, true)? } else { self.entry_path(path)? };
        let tree = self.tree.borrow();
        let (kind, len) = match tree.get(&path).ok_or(FileError::NotFound)? {
            ScenarioEntry::File(bytes) => (FileKind::File, bytes.len()),
            ScenarioEntry::Folder => (FileKind::Folder, 0),
            ScenarioEntry::Link(target) => (FileKind::Link, target.len()),
        };
        Ok(FileInfo { kind, len: u64::try_from(len).unwrap_or(u64::MAX) })
    }

    pub(super) fn file_path(&self, path: &Path) -> Result<PathBuf, FileError> {
        let path = self.walk(path, true)?;
        match self.tree.borrow().get(&path) {
            Some(ScenarioEntry::File(_)) => Ok(path),
            Some(_) => Err(FileError::NotAFile),
            None => Err(FileError::NotFound),
        }
    }

    pub(super) fn bytes_at(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        match self.tree.borrow().get(path) {
            Some(ScenarioEntry::File(bytes)) => Ok(bytes.clone()),
            Some(_) => Err(FileError::NotAFile),
            None => Err(FileError::NotFound),
        }
    }
}
