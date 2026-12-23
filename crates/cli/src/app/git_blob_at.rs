use ports::{Repo, RepoError};
use report::Oid;
use std::path::Path;

pub(crate) fn git_blob_at(repo: &dyn Repo, dir: &Path, oid: &Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
    repo.file_bytes_at_revision(dir, &ports::Oid(oid.as_str().to_string()), path)
}
