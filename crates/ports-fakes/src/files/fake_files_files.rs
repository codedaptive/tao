use super::fake_files_create::create;
use super::{FakeFiles, ScenarioEntry};
use ports::{DirEntry, FileError, FileKind, Files};
use std::collections::btree_map::Entry;
use std::path::{Component, Path, PathBuf};

impl Files for FakeFiles {
    fn read_text(&self, path: &Path) -> Result<String, FileError> {
        let path = self.walk(path, true)?;
        match self.tree.borrow().get(&path) {
            Some(ScenarioEntry::File(bytes)) => String::from_utf8(bytes.clone()).map_err(|_| FileError::NotText),
            _ => Err(FileError::NotAFile),
        }
    }

    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>> {
        let name = path.file_name()?;
        let path = self.walk(path.parent()?, true).ok()?.join(name);
        let tree = self.tree.borrow();
        let ScenarioEntry::File(bytes) = tree.get(&path)? else {
            return None;
        };
        Some(bytes[..bytes.len().min(usize::try_from(max).unwrap_or(usize::MAX))].to_vec())
    }

    fn read_no_follow(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        let relative = path.strip_prefix(folder).map_err(|_| FileError::Outside)?;
        if !relative.components().all(|part| matches!(part, Component::Normal(_))) {
            return Err(FileError::Outside);
        }
        let path = self.walk(path, false)?;
        match self.tree.borrow().get(&path) {
            Some(ScenarioEntry::File(bytes)) => Ok(bytes.clone()),
            _ => Err(FileError::NotAFile),
        }
    }

    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError> {
        let dir = self.resolve_dir(dir)?;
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

    fn resolve_dir(&self, dir: &Path) -> Result<PathBuf, FileError> {
        let path = self.walk(dir, true)?;
        match self.tree.borrow().get(&path) {
            Some(ScenarioEntry::Folder) => Ok(path),
            Some(_) => Err(FileError::NotAFolder),
            None => Err(FileError::NotFound),
        }
    }

    fn make_temp_dir(&self, stem: &str) -> Result<PathBuf, FileError> {
        create(self, stem, "", ScenarioEntry::Folder)
    }

    fn make_temp_file(&self, stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, FileError> {
        create(self, stem, &format!(".{ext}"), ScenarioEntry::File(bytes.to_vec()))
    }

    fn write_new_file(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, FileError> {
        let mut parts = Path::new(name).components();
        let (Some(Component::Normal(file)), None) = (parts.next(), parts.next()) else {
            return Err(FileError::Outside);
        };
        let path = self.resolve_dir(dir)?.join(file);
        let mut tree = self.tree.borrow_mut();
        let Entry::Vacant(entry) = tree.entry(path) else {
            return Err(FileError::Exists);
        };
        entry.insert(ScenarioEntry::File(bytes.to_vec()));
        Ok(dir.join(name))
    }

    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError> {
        let mut tree = self.tree.borrow_mut();
        match tree.get(dir) {
            Some(ScenarioEntry::Folder) => tree.retain(|path, _| !path.starts_with(dir)),
            Some(_) => return Err(FileError::NotAFolder),
            None => return Err(FileError::NotFound),
        }
        Ok(())
    }

    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError> {
        let mut tree = self.tree.borrow_mut();
        match tree.get(file) {
            Some(ScenarioEntry::File(_)) => tree.remove(file),
            Some(_) => return Err(FileError::NotAFile),
            None => return Err(FileError::NotFound),
        };
        Ok(())
    }
}
