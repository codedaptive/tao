use super::FakeRepo;
use ports::{Changes, ChangesSince};
use std::path::Path;

impl FakeRepo {
    pub fn with_changes(mut self, top: &Path, since: ChangesSince, changes: Changes) -> Self {
        self.copy_mut(top).changes.push((since, changes));
        self
    }
}
