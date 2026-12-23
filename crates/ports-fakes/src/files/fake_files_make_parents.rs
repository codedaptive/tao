use super::FakeFiles;
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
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
