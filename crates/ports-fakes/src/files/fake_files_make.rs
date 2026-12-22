use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::Path;

impl FakeFiles {
    pub(super) fn make(&self, path: &Path, entry: ScenarioEntry) -> Result<(), FileError> {
        self.insert_new(self.entry_path(path)?, entry)
    }
}
