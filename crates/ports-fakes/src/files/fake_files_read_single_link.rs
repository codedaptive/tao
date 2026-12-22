use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn read_single_link_in(&self, folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
        let bytes = self.read_no_follow(folder, path)?;
        let path = self.walk(path, false)?;
        if self.fifos.borrow().contains(&path) {
            return Err(FileError::NotAFile);
        }
        let tree = self.tree.borrow();
        let nodes = self.nodes.borrow();
        let Some(node) = nodes.get(&path) else {
            return Ok(bytes);
        };
        let count = nodes.iter().filter(|(name, id)| {
            *id == node && matches!(tree.get(*name), Some(ScenarioEntry::File(_)))
        }).count();
        if count > 1 {
            return Err(FileError::HardLinked);
        }
        Ok(bytes)
    }
}
