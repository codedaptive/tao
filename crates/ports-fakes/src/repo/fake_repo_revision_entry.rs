use super::FakeRepo;
use ports::{Oid, RepoError, RevisionEntryKind};
use std::path::Path;

impl FakeRepo {
    pub(super) fn revision_entry(
        &self, dir: &Path, revision: &Oid, path: &str,
    ) -> Result<Option<&(RevisionEntryKind, Vec<u8>)>, RepoError> {
        self.copy(dir)?;
        let commit = if matches!(revision.0.len(), 40 | 64) && revision.0.bytes().all(|b| b.is_ascii_hexdigit()) {
            self.commits.get(revision)
        } else {
            Some(self.commit(revision)?)
        };
        Ok(commit.and_then(|c| c.files.get(path)))
    }
}
