use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_file(self, path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Self {
        self.insert(path.as_ref(), ScenarioEntry::File(bytes.as_ref().to_vec()))
    }
}
