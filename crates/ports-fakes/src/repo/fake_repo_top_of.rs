use super::FakeRepo;
use ports::RepoError;
use std::path::{Path, PathBuf};

impl FakeRepo {
    pub(super) fn top_of(&self, dir: &Path) -> Result<PathBuf, RepoError> {
        let copies = self.copies.borrow();
        let unborn = self.unborn.borrow();
        dir.ancestors()
            .find(|p| copies.contains_key(*p) || unborn.contains(*p))
            .map(Path::to_owned)
            .ok_or(RepoError::NotAWorkingCopy)
    }
}
