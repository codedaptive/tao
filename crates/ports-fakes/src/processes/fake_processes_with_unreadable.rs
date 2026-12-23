use super::FakeProcesses;
use std::path::PathBuf;

impl FakeProcesses {
    pub fn with_unreadable_folder(mut self, path: impl Into<PathBuf>) -> Self {
        self.unreadable.push(path.into());
        self
    }
}
