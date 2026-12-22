use super::oid_of_revision::oid_of_revision;
use ports::{Repo, RepoError};
use report::Oid;
use std::path::Path;

pub(crate) fn git_commits_between(repo: &dyn Repo, dir: &Path, base: &Oid, head: &Oid) -> Result<Vec<Oid>, RepoError> {
    let revisions = repo.commits_between(
        dir,
        &ports::Oid(base.as_str().to_string()),
        &ports::Oid(head.as_str().to_string()),
    )?;
    let mut oids = Vec::with_capacity(revisions.len());
    for revision in revisions {
        oids.extend(oid_of_revision(Some(revision))?);
    }
    Ok(oids)
}
