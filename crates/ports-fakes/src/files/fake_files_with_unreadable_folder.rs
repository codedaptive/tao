use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_unreadable_folder(mut self, path: impl AsRef<Path>) -> Self {
        self.unreadable.insert(Path::new(ROOT).join(&path));
        self.insert(path.as_ref(), ScenarioEntry::Folder)
    }
}
