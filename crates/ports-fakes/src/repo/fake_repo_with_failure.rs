use super::{FakeRepo, RepoCall};
use ports::RepoError;

impl FakeRepo {
    pub fn with_failure(mut self, call: RepoCall, error: RepoError) -> Self {
        self.failures.push((call, error));
        self
    }
}
