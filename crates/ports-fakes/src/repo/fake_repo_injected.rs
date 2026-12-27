use super::{FakeRepo, RepoCall};
use ports::RepoError;

impl FakeRepo {
    pub(super) fn injected(&self, call: RepoCall) -> Result<(), RepoError> {
        let mut counts = self.counts.borrow_mut();
        match counts.iter_mut().find(|(key, _)| *key == call) {
            Some((_, count)) => *count += 1,
            None => counts.push((call, 1)),
        }
        match self.failures.iter().rev().find(|(key, _)| *key == call) {
            Some((_, error)) => Err(error.clone()),
            None => Ok(()),
        }
    }
}
