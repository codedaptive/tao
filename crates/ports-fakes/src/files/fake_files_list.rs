use super::{FakeFiles, ScenarioEntry};
use ports::{DirEntry, FileError, FileKind, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn list_in(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError> {
        let dir = self.resolve_dir(dir)?;
        if dir.ancestors().any(|path| self.unreadable.contains(path)) {
            return Err(FileError::Other("permission denied".into()));
        }
        let mut entries = Vec::new();
        for (path, entry) in self.tree.borrow().iter() {
            if path.parent() == Some(&dir) {
                let kind = match entry {
                    ScenarioEntry::File(_) => FileKind::File,
                    ScenarioEntry::Folder => FileKind::Folder,
                    ScenarioEntry::Link(_) => FileKind::Link,
                };
                entries.push(DirEntry { name: path.file_name().unwrap_or_default().to_owned(), kind });
            }
        }
        Ok(entries)
    }
}
