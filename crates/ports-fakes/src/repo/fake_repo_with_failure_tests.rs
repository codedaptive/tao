// codechi:test zut
use super::{FakeRepo, RepoCall};
use ports::{AddedLines, ChangesSince, CommitDetails, LineRange, Oid, Person, Repo, RepoError};
use std::path::Path;

#[test]
fn with_failure() {
    let top = Path::new("repo");
    let base = Oid("base".into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let setup = || {
        let details = CommitDetails {
            tree: Oid("tree".into()), parents: vec![], author: person.clone(), committer: person.clone(), message: "base".into(),
        };
        FakeRepo::new()
            .with_commit(base.clone(), details, vec![])
            .with_copy(top.into(), base.clone(), vec![], vec![], vec![], vec![])
            .with_added_lines(top, base.clone(), vec![AddedLines {
                path: "a".into(), lines: vec![LineRange { start: 2, end: 4 }],
            }])
    };
    for (case, repo, changes, root) in [
        (
            "changes only",
            setup().with_failure(RepoCall::Changes, RepoError::Unavailable),
            Err(RepoError::Unavailable),
            Ok(top.to_owned()),
        ),
        (
            "changes stopped",
            setup().with_failure(RepoCall::Changes, RepoError::Stopped { message: "stopped".into() }),
            Err(RepoError::Stopped { message: "stopped".into() }),
            Ok(top.to_owned()),
        ),
        (
            "last error wins",
            setup().with_failure(RepoCall::Changes, RepoError::Unavailable)
                .with_failure(RepoCall::Changes, RepoError::Failed { message: "boom".into(), exit_status: Some(1) }),
            Err(RepoError::Failed { message: "boom".into(), exit_status: Some(1) }),
            Ok(top.to_owned()),
        ),
        ("no failure", setup(), Ok(None), Ok(top.to_owned())),
        (
            "top only",
            setup().with_failure(RepoCall::Top, RepoError::Unavailable),
            Ok(None),
            Err(RepoError::Unavailable),
        ),
    ] {
        assert_eq!(repo.top(top), root, "{case}");
        assert_eq!(repo.tracked_entries(top), Ok(vec![]), "{case}");
        assert_eq!(repo.changes(top, &ChangesSince::LastRevision), changes, "{case}");
        assert_eq!(repo.added_lines(top, &base, &[]), Ok(vec![AddedLines {
            path: "a".into(), lines: vec![LineRange { start: 2, end: 4 }],
        }]), "{case}");
    }
}
