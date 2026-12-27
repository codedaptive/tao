use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, FileInfo, FileKind};
use std::path::Path;

impl FakeFiles {
    pub(super) fn info(&self, path: &Path, follow: bool) -> Result<FileInfo, FileError> {
        let path = if follow || program_path::folder_marked(path) {
            self.walk(path, true)?
        } else {
            self.entry_path(path)?
        };
        let tree = self.tree.borrow();
        let (kind, len) = match tree.get(&path).ok_or(FileError::NotFound)? {
            _ if self.fifos.borrow().contains(&path) => (FileKind::Other, 0),
            ScenarioEntry::File(bytes) => (FileKind::File, bytes.len()),
            ScenarioEntry::Folder => (FileKind::Folder, 0),
            ScenarioEntry::Link(_) => (FileKind::Link, 0),
        };
        let nodes = self.nodes.borrow();
        let key = nodes.get(&path).unwrap_or(&path);
        Ok(FileInfo {
            kind,
            len: u64::try_from(len).unwrap_or(u64::MAX),
            identity: Some((0, self.identity_of(&path))),
            mode: Some(self.modes.borrow().get(key).copied().unwrap_or(0o644)),
            reparse_point: self.reparse_points.borrow().contains(&path),
        })
    }
}
