use ports::{CommitSignature, Repo, RepoError};
use report::Oid;
use std::path::Path;

pub(crate) fn git_commit_signature(repo: &dyn Repo, dir: &Path, oid: &Oid) -> Result<CommitSignature, RepoError> {
    repo.commit_signature(dir, &ports::Oid(oid.as_str().to_string()))
}
