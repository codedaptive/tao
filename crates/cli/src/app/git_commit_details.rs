use ports::{CommitDetails, Repo, RepoError};
use report::Oid;
use std::path::Path;

pub(crate) fn git_commit_details(repo: &dyn Repo, dir: &Path, oid: &Oid) -> Result<CommitDetails, RepoError> {
    repo.commit_details(dir, &ports::Oid(oid.as_str().to_string()))
}
