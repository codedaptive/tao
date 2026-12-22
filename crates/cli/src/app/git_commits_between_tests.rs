// codechi:test zut
use super::git_commits_between::git_commits_between;
use ports::{CommitDetails, Oid, Person, RepoError};
use ports_fakes::{FakeRepo, RepoCall};
use std::path::Path;

#[test]
fn git_commits_between_rows() {
    let base = "0000000000000000000000000000000000000000";
    let a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let person = Person { name: "Pat".into(), email: "pat@example.org".into(), date: "2026-01-01".into() };
    let details = |parents| CommitDetails {
        tree: Oid("tree".into()), parents, author: person.clone(), committer: person.clone(), message: String::new(),
    };
    let history = |middle: &str| FakeRepo::new()
        .with_copy("repo".into(), Oid(b.into()), vec![], vec![], vec![], vec![])
        .with_commit(Oid(base.into()), details(vec![]), vec![])
        .with_commit(Oid(middle.into()), details(vec![Oid(base.into())]), vec![])
        .with_commit(Oid(b.into()), details(vec![Oid(middle.into())]), vec![]);
    for (row, repo, expected) in [
        ("oldest first", history(a), Ok(vec![a, b])),
        (
            "malformed revision returned by history", history("zzz"),
            Err(RepoError::Failed { message: "git named zzz, not a commit id".into(), exit_status: None }),
        ),
        (
            "history unavailable",
            history(a).with_failure(RepoCall::CommitsBetween, RepoError::Unavailable),
            Err(RepoError::Unavailable),
        ),
    ] {
        let actual = git_commits_between(
            &repo, Path::new("repo"), &report::Oid::parse(base).unwrap(), &report::Oid::parse(b).unwrap(),
        );
        assert_eq!(actual.as_ref().map(|ids| ids.iter().map(report::Oid::as_str).collect::<Vec<_>>()),
            expected.as_ref().cloned(), "{row}");
    }
}
