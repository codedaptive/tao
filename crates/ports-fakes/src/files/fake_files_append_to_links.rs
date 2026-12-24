use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub(super) fn append_to_links(&self, path: &Path, bytes: &[u8]) {
        let mut tree = self.tree.borrow_mut();
        let mut append = |name: &Path| {
            if let Some(ScenarioEntry::File(data)) = tree.get_mut(name) {
                data.extend_from_slice(bytes);
            }
        };
        append(path);
        let nodes = self.nodes.borrow();
        if let Some(node) = nodes.get(path) {
            for (name, key) in nodes.iter() {
                if name != path && key == node {
                    append(name);
                }
            }
        }
    }
}
