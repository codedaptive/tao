use super::{fake_repo_commit::Commit, FakeRepo};
use ports::{CommitDetails, CommitSignature, Oid, RevisionEntryKind, SignatureVerdict};

impl FakeRepo {
    pub fn with_entries(
        mut self,
        id: Oid,
        details: CommitDetails,
        entries: Vec<(String, RevisionEntryKind, Vec<u8>)>,
    ) -> Self {
        let signature = CommitSignature { verdict: SignatureVerdict::Unsigned, signer: None, key: None };
        let files = entries.into_iter().map(|(path, kind, bytes)| (path, (kind, bytes))).collect();
        self.commits.insert(id, Commit { details, signature, files });
        self
    }
}
