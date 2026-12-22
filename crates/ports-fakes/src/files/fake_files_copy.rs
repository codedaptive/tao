use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn copy(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        let bytes = self.read_bytes(from)?;
        self.refuse_marked_new(to)?;
        self.make(to, ScenarioEntry::File(bytes))
    }
}
