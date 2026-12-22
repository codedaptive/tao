use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::collections::btree_map::Entry;
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn make(&self, path: &Path, entry: ScenarioEntry) -> Result<(), FileError> {
        self.insert_new(self.entry_path(path)?, entry)
    }

    pub(super) fn insert_new(&self, path: PathBuf, entry: ScenarioEntry) -> Result<(), FileError> {
        let mut tree = self.tree.borrow_mut();
        let Entry::Vacant(slot) = tree.entry(path) else {
            return Err(FileError::Exists);
        };
        slot.insert(entry);
        Ok(())
    }

    pub(super) fn make_parents(&self, dir: &Path) -> Result<(), FileError> {
        let mut missing = Vec::new();
        for ancestor in dir.ancestors() {
            match self.resolve_dir(ancestor) {
                Ok(_) => break,
                Err(FileError::NotFound) => missing.push(ancestor),
                Err(error) => return Err(error),
            }
        }
        for path in missing.into_iter().rev() {
            self.make_dir(path)?;
        }
        Ok(())
    }
}
