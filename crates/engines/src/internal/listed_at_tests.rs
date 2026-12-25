// codechi:test zut
use crate::counted_repo::CountedRepo;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::listed_at::listed_at;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Oid, RepoError, RevisionEntryKind::File, TrackedEntry, WorkTreeState::{CheckedOut, LeftOut}};
use ports_fakes::{FakeRepo, RepoCall};
use rules::RelPath;
use std::cell::Cell;
use std::path::Path;

#[test]
fn listed_at_cases() {
    let top = Path::new(FAKE_TOP);
    let tracked = FakeRepo::new().with_copy(top.into(), Oid("abc".into()), vec![
        TrackedEntry { path: "pkg/keep".into(), kind: File, state: CheckedOut },
        TrackedEntry { path: "pkg/skip".into(), kind: File, state: LeftOut },
    ], vec![], vec![], vec![]);
    let failure = RepoError::Failed { message: "bad index".into(), exit_status: Some(128) };
    for (name, repo, expected) in [
        ("tracked", tracked, Ok(vec![RelPath::new("keep")])),
        ("untracked", fake_copy(&["pkg/new"]), Ok(vec![RelPath::new("new")])),
        ("outside", fake_copy(&["other/file"]), Ok(vec![])),
        ("tracked failure", fake_copy(&[]).with_failure(RepoCall::TrackedEntries, failure),
            Err(Stop::Failed { code: Some(128), stderr: "bad index".into() })),
    ] {
        let ports = EnginePorts { repo: &repo, ..fake_ports() };
        assert_eq!(listed_at(top, &top.join("pkg"), ports), expected, "{name}");
    }
}

#[test]
fn listed_at_asks_git_once_per_memo() {
    let top = Path::new(FAKE_TOP);
    let failure = RepoError::Failed { message: "bad index".into(), exit_status: Some(128) };
    for (name, inner, expected) in [
        ("listing", fake_copy(&["pkg/new"]), Ok(vec![RelPath::new("new")])),
        ("failure", fake_copy(&["pkg/new"]).with_failure(RepoCall::TrackedEntries, failure),
            Err(Stop::Failed { code: Some(128), stderr: "bad index".into() })),
    ] {
        let repo = CountedRepo { inner, listings: Cell::new(0) };
        let ports = EnginePorts { repo: &repo, ..fake_ports() };
        assert_eq!(listed_at(top, &top.join("pkg"), ports), expected, "{name}: first call");
        assert_eq!(listed_at(top, &top.join("pkg"), ports), expected, "{name}: second call");
        assert_eq!(repo.listings.get(), 1, "{name}");
    }
}
