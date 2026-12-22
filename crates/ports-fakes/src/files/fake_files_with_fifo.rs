use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_fifo(mut self, path: impl AsRef<Path>) -> Self {
        self.fifos.insert(Path::new(ROOT).join(&path));
        self.insert(path.as_ref(), ScenarioEntry::File(Vec::new()))
    }
}
