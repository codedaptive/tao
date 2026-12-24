use super::FakeFiles;
use std::path::Path;

impl FakeFiles {
    pub fn write_new_mode(&self, path: impl AsRef<Path>) -> Option<Option<u32>> {
        self.write_new_modes.borrow().get(path.as_ref()).copied()
    }
}
