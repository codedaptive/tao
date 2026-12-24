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

    type Probe<'a> = &'a dyn Fn(&FakeRepo) -> Result<(), RepoError>;
    let calls: &[(RepoCall, Probe<'_>)] = &[
        (RepoCall::Top, &|r| r.top(top).map(|root| assert_eq!(root, Path::new("repo")))),
        (RepoCall::ResolveRevision, &|r| r.resolve_revision(top, "HEAD").map(|_| ())),
        (RepoCall::CommitsBetween, &|r| r.commits_between(top, &base, &base).map(|_| ())),
        (RepoCall::CommitDetails, &|r| r.commit_details(top, &base).map(|_| ())),
        (RepoCall::CommitSignature, &|r| r.commit_signature(top, &base).map(|_| ())),
        (RepoCall::FileBytesAtRevision, &|r| r.file_bytes_at_revision(top, &base, "a").map(|_| ())),
        (RepoCall::ReadNoFollowAtRevision, &|r| r.read_no_follow_at_revision(top, &base, "a").map(|_| ())),
        (RepoCall::Changes, &|r| {
            r.changes(top, &ChangesSince::LastRevision).map(|changes| assert_eq!(changes, None))
        }),
        (RepoCall::AddedLines, &|r| {
            r.added_lines(top, &base, &[]).map(|lines| assert_eq!(lines, vec![AddedLines {
                path: "a".into(), lines: vec![LineRange { start: 2, end: 4 }],
            }]))
        }),
        (RepoCall::TrackedEntries, &|r| r.tracked_entries(top).map(|entries| assert!(entries.is_empty()))),
        (RepoCall::UntrackedEntries, &|r| r.untracked_entries(top).map(|_| ())),
        (RepoCall::IgnoredFolders, &|r| r.ignored_folders(top).map(|_| ())),
        (RepoCall::NestedRepositoryPins, &|r| r.nested_repository_pins(top).map(|_| ())),
        (RepoCall::MakeWorkingCopyAt, &|r| r.make_working_copy_at(top, &base, Path::new("copy"))),
        (RepoCall::Init, &|r| r.init(top)),
    ];

    let clean = setup();
    for &(call, invoke) in calls {
        assert_eq!(invoke(&clean), Ok(()), "no failure: {call:?}");
        let repo = setup().with_failure(call, RepoError::Unavailable);
        assert_eq!(invoke(&repo), Err(RepoError::Unavailable), "{call:?} only");
        for &(other, check) in calls {
            if other != call {
                assert_eq!(check(&repo), Ok(()), "{call:?} must not affect {other:?}");
            }
        }
    }

    for (case, repo, expected) in [
        (
            "changes stopped",
            setup().with_failure(RepoCall::Changes, RepoError::Stopped { message: "stopped".into() }),
            RepoError::Stopped { message: "stopped".into() },
        ),
        (
            "last error wins",
            setup().with_failure(RepoCall::Changes, RepoError::Unavailable)
                .with_failure(RepoCall::Changes, RepoError::Failed { message: "boom".into(), exit_status: Some(1) }),
            RepoError::Failed { message: "boom".into(), exit_status: Some(1) },
        ),
    ] {
        assert_eq!(repo.changes(top, &ChangesSince::LastRevision), Err(expected), "{case}");
        assert_eq!(repo.top(top), Ok("repo".into()), "{case}");
    }
}
