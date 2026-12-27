use super::FakeFiles;
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn rename_in(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.file_path(from)?;
        let from = self.entry_path(from)?;
        self.refuse_marked_new(to)?;
        let to = self.entry_path(to)?;
        if self.resolve_dir(&to).is_ok() {
            return Err(FileError::NotAFile);
        }
        let mut tree = self.tree.borrow_mut();
        let same_node = {
            let nodes = self.nodes.borrow();
            nodes.get(&from).unwrap_or(&from) == nodes.get(&to).unwrap_or(&to)
        };
        if same_node {
            return Ok(());
        }
        let entry = tree.remove(&from).ok_or(FileError::NotFound)?;
        self.forget_entry(&to);
        tree.insert(to.clone(), entry);
        let mut nodes = self.nodes.borrow_mut();
        nodes.remove(&to);
        if let Some(node) = nodes.remove(&from) {
            nodes.insert(to.clone(), node);
            for key in nodes.values_mut().filter(|key| **key == from) {
                key.clone_from(&to);
            }
        }
        let mut reparse_points = self.reparse_points.borrow_mut();
        if reparse_points.remove(&from) {
            reparse_points.insert(to.clone());
        }
        let mut modes = self.modes.borrow_mut();
        if let Some(mode) = modes.remove(&from) {
            modes.insert(to.clone(), mode);
        }
        let mut identities = self.identities.borrow_mut();
        if let Some(id) = identities.remove(&from) {
            identities.insert(to, id);
        }
        Ok(())
    }
}
