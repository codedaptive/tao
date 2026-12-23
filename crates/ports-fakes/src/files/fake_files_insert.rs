use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub(super) fn insert(mut self, path: &Path, entry: ScenarioEntry) -> Self {
        let path = Path::new(ROOT).join(path);
        self.forget_entry(&path);
        let tree = self.tree.get_mut();
        for parent in path.ancestors().skip(1) {
            tree.entry(parent.to_owned()).or_insert(ScenarioEntry::Folder);
        }
        self.nodes.get_mut().remove(&path);
        tree.insert(path, entry);
        self
    }
}
