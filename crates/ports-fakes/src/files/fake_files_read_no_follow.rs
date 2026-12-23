use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::{Component, Path};

impl FakeFiles {
    pub(super) fn read_no_follow_in(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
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
}
