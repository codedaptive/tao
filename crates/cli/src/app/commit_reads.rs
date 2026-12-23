use ports::{CommitDetails, CommitSignature, RepoError};
use report::Oid;
use std::path::Path;

pub(crate) struct CommitReads<'a> {
    pub commits_between: &'a dyn Fn(&Path, &Oid, &Oid) -> Result<Vec<Oid>, RepoError>,
    pub commit_details: &'a dyn Fn(&Path, &Oid) -> Result<CommitDetails, RepoError>,
    pub commit_signature: &'a dyn Fn(&Path, &Oid) -> Result<CommitSignature, RepoError>,
    pub blob_at: &'a dyn Fn(&Path, &Oid, &str) -> Result<Option<Vec<u8>>, RepoError>,
}
