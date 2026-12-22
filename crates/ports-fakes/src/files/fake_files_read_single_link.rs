use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn read_single_link_in(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        let result = self.read_no_follow(folder, path);
        if matches!(result, Err(FileError::Outside)) {
            return result;
        }
        let root = Path::new(super::fake_files_root::ROOT);
        if let Some(dir) = path.ancestors().skip(1).filter(|dir| self.unreadable.contains(&root.join(dir))).last() {
            return Err(FileError::FolderUnreadable(dir.to_owned()));
        }
        let resolved = self.walk(path, false);
        if resolved == Err(FileError::NotAFolder) {
            return Err(FileError::Link);
        }
        let bytes = result?;
        let path = resolved?;
        if self.fifos.contains(&path) {
            return Err(FileError::NotAFile);
        }
        let Some(node) = self.nodes.get(&path) else {
            return Ok(bytes);
        };
        let tree = self.tree.borrow();
        let count = self.nodes.iter().filter(|(name, id)| {
            *id == node && matches!(tree.get(*name), Some(ScenarioEntry::File(_)))
        }).count();
        match count {
            0 => Err(FileError::Changed),
            1 => Ok(bytes),
            _ => Err(FileError::HardLinked),
        }
    }
}
