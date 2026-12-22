use super::FakeFiles;
use std::path::Path;

impl FakeFiles {
    pub(super) fn identity_of(&self, path: &Path) -> u64 {
        let nodes = self.nodes.borrow();
        let key = nodes.get(path).map_or(path, |node| node.as_path());
        *self.identities.borrow_mut().entry(key.to_owned()).or_insert_with(|| {
            let id = self.next_identity.get();
            self.next_identity.set(id + 1);
            id
        })
    }
}
