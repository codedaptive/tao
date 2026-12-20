// codechi:test zut
use crate::ReportError;
use ports::{
    AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, CommitDetails, LineRange, Oid,
    Person, RepoError,
};
use ports_fakes::{FakeRepo, RepoCall};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[test]
fn added_since() {
    use crate::base::added_since;

    let top = Path::new("repo");
    let base = Oid("base".into());
    let person = Person {
        name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into(),
    };
    let setup = || {
        let details = CommitDetails {
            tree: Oid("tree".into()), parents: vec![], author: person.clone(),
            committer: person.clone(), message: "base".into(),
        };
        FakeRepo::new()
            .with_commit(base.clone(), details, vec![])
            .with_copy(top.into(), base.clone(), vec![], vec![], vec![], vec![])
            .with_added_lines(top, base.clone(), vec![AddedLines {
                path: "a".into(), lines: vec![LineRange { start: 2, end: 4 }],
            }])
    };
    let failure = RepoError::Failed { message: "boom".into(), exit_status: Some(1) };
    let ranges = BTreeMap::from([(PathBuf::from("a"), vec![2..4])]);
    for (case, repo, expected) in [
        (
            "changes fails alone",
            setup().with_failure(RepoCall::Changes, failure.clone()),
            Err(failure),
        ),
        (
            "added_lines fails",
            setup().with_failure(RepoCall::AddedLines, RepoError::Unavailable),
            Err(RepoError::Unavailable),
        ),
        ("both answer, changes Ok(None)", setup(), Ok((ranges.clone(), vec![]))),
        (
            "both answer with changes",
            setup().with_changes(top, ChangesSince::Revision(base.clone()), Changes {
                paths: vec![ChangedPath { path: "a".into(), kind: ChangeKind::Added }],
                patch: None,
            }),
            Ok((ranges, vec![ChangedPath { path: "a".into(), kind: ChangeKind::Added }])),
        ),
    ] {
        let actual = added_since(&repo, top, &base).map_err(|e| match e {
            ReportError::Vcs(e) => e,
            other => panic!("{case}: {other:?}"),
        });
        assert_eq!(actual, expected, "{case}");
    }
}
