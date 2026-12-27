// codechi:test zut
use super::{FakeRepo, RepoCall};
use ports::{AddedLines, ChangesSince, CommitDetails, LineRange, Oid, Person, Repo, RepoError};
use std::path::Path;

#[test]
fn calls() {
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
    let probes: &[(RepoCall, Probe<'_>)] = &[
        (RepoCall::Top, &|r| r.top(top).map(|_| ())),
        (RepoCall::ResolveRevision, &|r| r.resolve_revision(top, "HEAD").map(|_| ())),
        (RepoCall::CommitsBetween, &|r| r.commits_between(top, &base, &base).map(|_| ())),
        (RepoCall::CommitDetails, &|r| r.commit_details(top, &base).map(|_| ())),
        (RepoCall::CommitSignature, &|r| r.commit_signature(top, &base).map(|_| ())),
        (RepoCall::FileBytesAtRevision, &|r| r.file_bytes_at_revision(top, &base, "a").map(|_| ())),
        (RepoCall::ReadNoFollowAtRevision, &|r| r.read_no_follow_at_revision(top, &base, "a").map(|_| ())),
        (RepoCall::Changes, &|r| r.changes(top, &ChangesSince::LastRevision).map(|_| ())),
        (RepoCall::AddedLines, &|r| r.added_lines(top, &base, &[]).map(|_| ())),
        (RepoCall::TrackedEntries, &|r| r.tracked_entries(top).map(|_| ())),
        (RepoCall::UntrackedEntries, &|r| r.untracked_entries(top).map(|_| ())),
        (RepoCall::IgnoredFolders, &|r| r.ignored_folders(top).map(|_| ())),
        (RepoCall::NestedRepositoryPins, &|r| r.nested_repository_pins(top).map(|_| ())),
        (RepoCall::MakeWorkingCopyAt, &|r| r.make_working_copy_at(top, &base, Path::new("copy"))),
        (RepoCall::Init, &|r| r.init(top)),
    ];

    let fresh = setup();
    for &(call, _) in probes {
        assert_eq!(fresh.calls(call), 0, "fresh: {call:?}");
    }
    for &(call, invoke) in probes {
        let repo = setup();
        assert_eq!(invoke(&repo), Ok(()), "invoke: {call:?}");
        assert_eq!(repo.calls(call), 1, "once: {call:?}");
        for &(other, _) in probes {
            if other != call {
                assert_eq!(repo.calls(other), 0, "{call:?} must not count {other:?}");
            }
        }
        let failed = setup().with_failure(call, RepoError::Unavailable);
        assert_eq!(invoke(&failed), Err(RepoError::Unavailable), "failure: {call:?}");
        assert_eq!(failed.calls(call), 1, "failed call counted: {call:?}");
    }
    let repo = setup();
    assert_eq!(repo.top(top), Ok(top.into()), "twice: first call");
    assert_eq!(repo.top(top), Ok(top.into()), "twice: second call");
    assert_eq!(repo.calls(RepoCall::Top), 2, "twice: Top");
}
