use super::fake_files_create::create;
use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use ports::{DirEntry, FileError, FileInfo, Files};
use std::path::{Component, Path, PathBuf};

impl Files for FakeFiles {
    fn read_text(&self, path: &Path) -> Result<String, FileError> {
        String::from_utf8(self.read_bytes(path)?).map_err(|_| FileError::NotText)
    }

    fn read_bytes(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        self.bytes_at(&self.walk(path, true)?)
    }

    fn read_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        self.info(path, true)
    }

    fn read_link_info(&self, path: &Path) -> Result<FileInfo, FileError> {
        self.info(path, false)
    }

    fn resolve_file(&self, path: &Path) -> Result<PathBuf, FileError> {
        self.file_path(path)
    }

    fn make_dir(&self, dir: &Path) -> Result<(), FileError> {
        if program_path::folder_marked(dir) {
            match self.walk(dir, true) {
                Ok(_) => return Err(FileError::Exists),
                Err(FileError::NotFound) if !program_path::dot_marked(dir) => {}
                Err(error) => return Err(error),
            }
        }
        self.make(dir, ScenarioEntry::Folder)
    }

    fn make_dir_all(&self, dir: &Path) -> Result<(), FileError> {
        if program_path::dot_marked(dir) {
            return self.resolve_dir(dir).map(|_| ());
        }
        self.make_parents(dir)
    }

    fn make_link(&self, target: &Path, link: &Path) -> Result<(), FileError> {
        self.link(target, link)
    }

    fn copy_file(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.copy(from, to)
    }

    fn remove_entry(&self, path: &Path) -> Result<(), FileError> {
        self.remove_one(path)
    }

    fn read_head(&self, path: &Path, max: u64) -> Option<Vec<u8>> {
        if program_path::folder_marked(path) || self.unreadable_above(path).is_some() {
            return None;
        }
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
        if let Some(dir) = self.unreadable_above(path) {
            return Err(FileError::FolderUnreadable(dir));
        }
        let marked = program_path::folder_marked(path);
        if marked {
            self.walk(path, true)?;
        }
        let path = match self.walk(path, false) {
            Err(FileError::NotAFolder) if !marked => return Err(FileError::Link),
            result => result?,
        };
        match self.tree.borrow().get(&path) {
            Some(ScenarioEntry::File(bytes)) => Ok(bytes.clone()),
            _ => Err(FileError::NotAFile),
        }
    }

    fn read_single_link(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        self.read_single_link_in(folder, path)
    }

    fn list(&self, dir: &Path) -> Result<Vec<DirEntry>, FileError> {
        self.list_in(dir)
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
        let resolved = self.resolve_dir(dir)?;
        if self.unreadable.contains(&resolved) {
            return Err(FileError::Other("permission denied".into()));
        }
        self.insert_new(resolved.join(file), ScenarioEntry::File(bytes.to_vec()))?;
        Ok(dir.join(name))
    }

    fn remove_temp_dir(&self, dir: &Path) -> Result<(), FileError> {
        if self.unreadable_above(dir).is_some() || self.unreadable.contains(&Path::new(ROOT).join(dir)) {
            return Err(FileError::Other("permission denied".into()));
        }
        let mut tree = self.tree.borrow_mut();
        match tree.get(dir) {
            Some(ScenarioEntry::Folder) => tree.retain(|path, _| !path.starts_with(dir)),
            Some(_) => return Err(FileError::NotAFolder),
            None => return Err(FileError::NotFound),
        }
        self.nodes.borrow_mut().retain(|path, _| !path.starts_with(dir));
        Ok(())
    }

    fn remove_temp_file(&self, file: &Path) -> Result<(), FileError> {
        if self.unreadable_above(file).is_some() {
            return Err(FileError::Other("permission denied".into()));
        }
        let mut tree = self.tree.borrow_mut();
        match tree.get(file) {
            Some(ScenarioEntry::File(_)) if program_path::folder_marked(file) => return Err(FileError::NotAFolder),
            Some(ScenarioEntry::File(_)) => tree.remove(file),
            Some(_) => return Err(FileError::NotAFile),
            None => return Err(FileError::NotFound),
        };
        self.nodes.borrow_mut().remove(file);
        Ok(())
    }
}
