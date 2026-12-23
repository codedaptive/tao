use super::{fake_repo_working_copy::WorkingCopy, FakeRepo};
use ports::RepoError;
use std::cell::Ref;
use std::path::Path;

impl FakeRepo {
    pub(super) fn copy(&self, dir: &Path) -> Result<Ref<'_, WorkingCopy>, RepoError> {
        let top = self.top_of(dir)?;
        Ref::filter_map(self.copies.borrow(), |copies| copies.get(&top))
            .map_err(|_| RepoError::Failed { message: "unborn repository".into(), exit_status: Some(128) })
    }
}
