use super::FakeRepo;
use ports::{CommitSignature, Oid};

impl FakeRepo {
    pub fn with_signature(mut self, id: &Oid, signature: CommitSignature) -> Self {
        let Some(commit) = self.commits.get_mut(id) else { panic!("register commit before signature: {id:?}") };
        commit.signature = signature;
        self
    }
}
