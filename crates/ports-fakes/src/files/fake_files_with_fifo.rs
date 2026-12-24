use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_fifo(mut self, path: impl AsRef<Path>) -> Self {
        let key = Path::new(ROOT).join(path.as_ref());
        self = self.insert(path.as_ref(), ScenarioEntry::File(Vec::new()));
        self.fifos.get_mut().insert(key.clone());
        self.modes.get_mut().insert(key, 0o600);
        self
    }
}
