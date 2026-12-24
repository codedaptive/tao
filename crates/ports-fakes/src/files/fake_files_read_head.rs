use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub(super) fn read_head_in(&self, path: &Path, max: u64) -> Option<Vec<u8>> {
        if program_path::folder_marked(path) || self.unreadable_above(path).is_some() {
            return None;
        }
        let name = path.file_name()?;
        let path = self.walk(path.parent()?, true).ok()?.join(name);
        if self.fifos.borrow().contains(&path) {
            return None;
        }
        let tree = self.tree.borrow();
        let ScenarioEntry::File(bytes) = tree.get(&path)? else {
            return None;
        };
        Some(bytes[..bytes.len().min(usize::try_from(max).unwrap_or(usize::MAX))].to_vec())
    }
}
