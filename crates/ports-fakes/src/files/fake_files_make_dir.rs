use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn make_dir_in(&self, dir: &Path) -> Result<(), FileError> {
        if program_path::folder_marked(dir) {
            match self.walk(dir, true) {
                Ok(_) => return Err(FileError::Exists),
                Err(FileError::NotFound) if !program_path::dot_marked(dir) => {}
                Err(error) => return Err(error),
            }
        }
        self.make(dir, ScenarioEntry::Folder)
    }
}
