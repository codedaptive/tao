// codechi:test zut
use super::{FakeRepo, RepoCall};
use ports::RevisionEntryKind::{ExecutableFile, File, Link, NestedRepository};
use ports::{CommitDetails, Oid, Person, Repo, RepoError};
use std::path::Path;

#[test]
fn with_entries() {
    let top = Path::new("repo");
    let id = Oid("base".into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: Oid("tree".into()), parents: vec![], author: person.clone(), committer: person, message: "base".into(),
    };
    let repo = FakeRepo::new()
        .with_entries(id.clone(), details, vec![
            ("f.txt".into(), File, b"plain\n".to_vec()),
            ("run.sh".into(), ExecutableFile, b"#!/bin/sh\n".to_vec()),
            ("dir/inner.txt".into(), File, b"inner\n".to_vec()),
            ("link".into(), Link, b"dir".to_vec()),
            ("sub".into(), NestedRepository, b"1234567890123456789012345678901234567890".to_vec()),
        ])
        .with_copy(top.into(), id.clone(), vec![], vec![], vec![], vec![]);
    assert_eq!(repo.file_bytes_at_revision(top, &id, "link"), Ok(Some(b"dir".to_vec())));

    let copy = Path::new("copy");
    assert_eq!(repo.make_working_copy_at(top, &id, copy), Ok(()));
    let entries = repo.tracked_entries(copy).expect("checkout");
    assert_eq!(entries.iter().map(|e| (e.path.as_path(), e.kind)).collect::<Vec<_>>(), [
        (Path::new("dir/inner.txt"), File),
        (Path::new("f.txt"), File),
        (Path::new("link"), Link),
        (Path::new("run.sh"), ExecutableFile),
        (Path::new("sub"), NestedRepository),
    ]);

    let repo = repo.with_failure(RepoCall::ReadNoFollowAtRevision, RepoError::Unavailable);
    assert_eq!(repo.read_no_follow_at_revision(top, &id, "f.txt"), Err(RepoError::Unavailable));
}
