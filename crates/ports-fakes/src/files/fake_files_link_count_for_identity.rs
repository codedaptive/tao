use super::{FakeFiles, ScenarioEntry};

impl FakeFiles {
    pub(super) fn link_count_for_identity(&self, identity: u64) -> usize {
        let nodes = self.nodes.borrow();
        let identities = self.identities.borrow();
        self.tree.borrow().iter().filter(|(name, entry)| {
            matches!(entry, ScenarioEntry::File(_))
                && identities.get(nodes.get(*name).unwrap_or(*name)) == Some(&identity)
        }).count()
    }
}
