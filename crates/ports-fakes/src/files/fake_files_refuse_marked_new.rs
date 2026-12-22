use super::FakeFiles;
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn refuse_marked_new(&self, path: &Path) -> Result<(), FileError> {
        if program_path::folder_marked(path) {
            self.walk(path, true)?;
            return Err(FileError::Exists);
        }
        Ok(())
    }
}
