use super::{fake_repo_commit::Commit, fake_repo_full_hex::full_hex, FakeRepo};
use ports::{Oid, RepoError};

impl FakeRepo {
    pub(super) fn commit(&self, id: &Oid) -> Result<&Commit, RepoError> {
        self.commits
            .get(full_hex(id).as_ref().unwrap_or(id))
            .ok_or_else(|| RepoError::Failed {
                message: "unknown commit".into(),
                exit_status: Some(128),
            })
    }
}
