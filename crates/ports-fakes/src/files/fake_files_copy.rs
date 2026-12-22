use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn copy(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        self.make(to, ScenarioEntry::File(self.read_bytes(from)?))
    }
}
