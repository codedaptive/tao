use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn link_count_at(&self, path: &Path) -> Result<usize, FileError> {
        let path = self.link_check_path(path)?;
        let tree = self.tree.borrow();
        let nodes = self.nodes.borrow();
        let Some(node) = nodes.get(&path) else {
            return Ok(1);
        };
        Ok(nodes.iter().filter(|(name, id)| {
            *id == node && matches!(tree.get(*name), Some(ScenarioEntry::File(_)))
        }).count())
    }
}
