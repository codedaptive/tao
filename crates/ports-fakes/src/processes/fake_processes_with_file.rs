use super::FakeProcesses;
use std::path::PathBuf;

impl FakeProcesses {
    pub fn with_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.files.insert(path.into(), None);
        self
    }
}
