use super::{fake_repo_full_hex::full_hex, FakeRepo};
use ports::{Oid, RepoError, RevisionEntryKind};
use std::path::Path;

impl FakeRepo {
    pub(super) fn revision_entry(
        &self, dir: &Path, revision: &Oid, path: &str,
    ) -> Result<Option<&(RevisionEntryKind, Vec<u8>)>, RepoError> {
        self.copy(dir)?;
        let commit = match full_hex(revision) {
            Some(id) => self.commits.get(&id),
            None => Some(self.commit(revision)?),
        };
        Ok(commit.and_then(|c| c.files.get(path)))
    }
}
