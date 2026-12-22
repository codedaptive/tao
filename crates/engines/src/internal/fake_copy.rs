use crate::fake_top::FAKE_TOP;
use ports::{CommitDetails, Oid, Person};
use ports_fakes::FakeRepo;

pub(crate) fn fake_copy(untracked: &[&str]) -> FakeRepo {
    let head = Oid("abc".into());
    let author = Person { name: "A".into(), email: "a@example.invalid".into(), date: "2026-01-01".into() };
    let details = CommitDetails {
        tree: Oid("def".into()), parents: vec![], author: author.clone(), committer: author, message: "base".into(),
    };
    FakeRepo::new().with_commit(head.clone(), details, vec![]).with_copy(
        FAKE_TOP.into(), head, vec![], untracked.iter().map(|path| (*path).into()).collect(), vec![], vec![],
    )
}
