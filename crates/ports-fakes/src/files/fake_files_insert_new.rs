use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::collections::btree_map::Entry;
use std::path::PathBuf;

impl FakeFiles {
    pub(super) fn insert_new(&self, path: PathBuf, entry: ScenarioEntry) -> Result<(), FileError> {
        let mut tree = self.tree.borrow_mut();
        let Entry::Vacant(slot) = tree.entry(path) else {
            return Err(FileError::Exists);
        };
        self.nodes.borrow_mut().remove(slot.key());
        self.reparse_points.borrow_mut().remove(slot.key());
        slot.insert(entry);
        Ok(())
    }
}
