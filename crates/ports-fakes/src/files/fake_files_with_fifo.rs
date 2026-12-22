use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_fifo(mut self, path: impl AsRef<Path>) -> Self {
        self = self.insert(path.as_ref(), ScenarioEntry::File(Vec::new()));
        self.fifos.get_mut().insert(Path::new(ROOT).join(path));
        self
    }
}
