use super::FakeRepo;
use ports::{CommitDetails, Oid, RevisionEntryKind};

impl FakeRepo {
    pub fn with_commit(self, id: Oid, details: CommitDetails, files: Vec<(String, Vec<u8>)>) -> Self {
        self.with_entries(
            id,
            details,
            files.into_iter().map(|(path, bytes)| (path, RevisionEntryKind::File, bytes)).collect(),
        )
    }
}
