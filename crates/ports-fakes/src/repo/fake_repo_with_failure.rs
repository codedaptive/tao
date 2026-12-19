use super::{FakeRepo, RepoCall};
use ports::RepoError;

impl FakeRepo {
    pub fn with_failure(mut self, call: RepoCall, error: RepoError) -> Self {
        self.failures.push((call, error));
        self
    }

    pub(super) fn injected(&self, call: RepoCall) -> Result<(), RepoError> {
        match self.failures.iter().rev().find(|(key, _)| *key == call) {
            Some((_, error)) => Err(error.clone()),
            None => Ok(()),
        }
    }
}
