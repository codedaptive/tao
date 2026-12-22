use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn remove_temp_file_in(&self, file: &Path) -> Result<(), FileError> {
        if self.unreadable_above(file).is_some() {
            return Err(Self::permission_denied());
        }
        let mut tree = self.tree.borrow_mut();
        match tree.get(file) {
            Some(ScenarioEntry::File(_)) if program_path::folder_marked(file) => return Err(FileError::NotAFolder),
            Some(ScenarioEntry::File(_)) => tree.remove(file),
            Some(_) => return Err(FileError::NotAFile),
            None => return Err(FileError::NotFound),
        };
        self.forget_entry(file);
        self.nodes.borrow_mut().remove(file);
        Ok(())
    }
}
