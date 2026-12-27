use super::FakeFiles;
use std::collections::BTreeMap;
use std::path::Path;

impl FakeFiles {
    pub(super) fn forget_entry(&self, path: &Path) {
        self.fifos.borrow_mut().retain(|key| !key.starts_with(path));
        self.reparse_points
            .borrow_mut()
            .retain(|key| !key.starts_with(path));
        let mut identities = self.identities.borrow_mut();
        let mut modes = self.modes.borrow_mut();
        let mut survivors = BTreeMap::new();
        for (name, node) in self.nodes.borrow_mut().iter_mut() {
            if node.starts_with(path) && !name.starts_with(path) {
                let key = survivors.entry(node.clone()).or_insert_with(|| name.clone());
                if let Some(id) = identities.remove(node) {
                    identities.insert(key.clone(), id);
                }
                if let Some(mode) = modes.remove(node) {
                    modes.insert(key.clone(), mode);
                }
                node.clone_from(key);
            }
        }
        modes.retain(|key, _| !key.starts_with(path));
        identities.retain(|key, _| !key.starts_with(path));
    }
}
