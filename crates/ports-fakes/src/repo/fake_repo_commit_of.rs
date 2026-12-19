use super::{fake_repo_commit::Commit, FakeRepo};
use ports::{Oid, RepoError};

impl FakeRepo {
    pub(super) fn commit(&self, id: &Oid) -> Result<&Commit, RepoError> {
        self.commits.get(id).ok_or_else(|| RepoError::Failed {
            message: "unknown commit".into(),
            exit_status: Some(128),
        })
    }
}
