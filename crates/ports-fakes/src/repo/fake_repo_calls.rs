use super::{FakeRepo, RepoCall};

impl FakeRepo {
    pub fn calls(&self, call: RepoCall) -> u64 {
        self.counts
            .borrow()
            .iter()
            .find(|(key, _)| *key == call)
            .map_or(0, |(_, count)| *count)
    }
}
