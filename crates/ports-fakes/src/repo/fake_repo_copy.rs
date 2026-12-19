use super::{fake_repo_working_copy::WorkingCopy, FakeRepo};
use ports::RepoError;
use std::cell::Ref;
use std::path::Path;

impl FakeRepo {
    pub(super) fn copy(&self, dir: &Path) -> Result<Ref<'_, WorkingCopy>, RepoError> {
        let top = self.top_of(dir)?;
        Ok(Ref::map(self.copies.borrow(), |copies| &copies[&top]))
    }
}
