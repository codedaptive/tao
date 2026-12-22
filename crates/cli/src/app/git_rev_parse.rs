use super::oid_of_revision::oid_of_revision;
use ports::{Repo, RepoError};
use report::Oid;
use std::path::Path;

pub(crate) fn git_rev_parse(repo: &dyn Repo, dir: &Path, name: &str) -> Result<Option<Oid>, RepoError> {
    repo.resolve_revision(dir, name).and_then(oid_of_revision)
}
