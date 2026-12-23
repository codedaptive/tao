use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_folder(self, path: impl AsRef<Path>) -> Self {
        self.insert(path.as_ref(), ScenarioEntry::Folder)
    }
}
