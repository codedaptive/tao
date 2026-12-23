use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn append_in(&self, path: &Path, bytes: &[u8]) -> Result<(), FileError> {
        self.refuse_marked_new(path)?;
        let path = self.entry_path(path)?;
        if self.fifos.borrow().contains(&path) {
            return Err(FileError::NotAFile);
        }
        let mut tree = self.tree.borrow_mut();
        match tree.entry(path.clone()).or_insert_with(|| ScenarioEntry::File(Vec::new())) {
            ScenarioEntry::Link(_) => return Err(FileError::Link),
            ScenarioEntry::Folder => return Err(FileError::NotAFile),
            ScenarioEntry::File(data) => data.extend_from_slice(bytes),
        }
        let nodes = self.nodes.borrow();
        if let Some(node) = nodes.get(&path) {
            for (name, key) in nodes.iter() {
                if name != &path && key == node {
                    if let Some(ScenarioEntry::File(data)) = tree.get_mut(name) {
                        data.extend_from_slice(bytes);
                    }
                }
            }
        }
        Ok(())
    }
}
