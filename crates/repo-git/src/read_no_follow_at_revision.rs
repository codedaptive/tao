use crate::repo_error::repo_error;
use ccvcslib::{Revision, RevisionEntryKind, TreeEntry, VcsError};
use ports::RepoError;

pub(super) fn read_no_follow_at_revision(
    entry: Result<Option<TreeEntry>, VcsError>,
    contents: impl FnOnce(Revision) -> Result<Vec<Vec<u8>>, VcsError>,
    file_bytes: impl FnOnce() -> Result<Option<Vec<u8>>, VcsError>,
) -> Result<Option<Vec<u8>>, RepoError> {
    use RevisionEntryKind::{ExecutableFile, File};

    match entry {
        Ok(Some(TreeEntry { id, kind: File | ExecutableFile })) => {
            Ok(contents(id).map_err(repo_error)?.into_iter().next())
        }
        Ok(_) => Ok(None),
        Err(_) => file_bytes().map(|_| None).map_err(repo_error),
    }
}
