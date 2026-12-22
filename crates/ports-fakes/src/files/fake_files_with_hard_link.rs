use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_hard_link(mut self, path: impl AsRef<Path>, existing: impl AsRef<Path>) -> Self {
        let existing = Path::new(ROOT).join(existing);
        let bytes = self.bytes_at(&existing).unwrap_or_else(|e| panic!("hard link to {existing:?}: {e}"));
        let nodes = self.nodes.get_mut();
        let node = nodes.entry(existing).or_insert_with_key(|name| name.clone()).clone();
        let mut files = self.insert(path.as_ref(), ScenarioEntry::File(bytes));
        files.nodes.get_mut().insert(Path::new(ROOT).join(path), node);
        files
    }
}
