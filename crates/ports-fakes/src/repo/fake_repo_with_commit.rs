use super::{fake_repo_commit::Commit, FakeRepo};
use ports::{CommitDetails, CommitSignature, Oid, SignatureVerdict};

impl FakeRepo {
    pub fn with_commit(mut self, id: Oid, details: CommitDetails, files: Vec<(String, Vec<u8>)>) -> Self {
        let signature = CommitSignature { verdict: SignatureVerdict::Unsigned, signer: None, key: None };
        self.commits.insert(id, Commit { details, signature, files: files.into_iter().collect() });
        self
    }
}
