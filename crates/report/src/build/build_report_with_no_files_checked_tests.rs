// codechi:test zut
use super::build_report_with_no_files_checked;
use crate::{ApprovalCheck, Oid, ReportError, ReportPorts};
use ports::{CommitDetails, Person, RepoError};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo, RepoCall};
use rules::RuleFile;
use std::path::PathBuf;

#[test]
fn a_failed_untracked_listing_is_vcs() {
    let top = PathBuf::from("repo");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    let error = RepoError::Failed { message: "untracked listing failed".into(), exit_status: Some(42) };
    let repo = FakeRepo::new()
        .with_entries(id.clone(), details, vec![])
        .with_copy(top.clone(), id, vec![], vec![], vec![], vec![])
        .with_failure(RepoCall::UntrackedEntries, error.clone());
    let result = build_report_with_no_files_checked(
        &RuleFile::new(top.clone()),
        vec![],
        Some((&top, &Oid::parse(revision).unwrap())),
        vec![],
        &ApprovalCheck::default(),
        &ReportPorts { repo: &repo, files: &FakeFiles::new().with_folder(&top), clock: &FakeClock::new(0) },
    );
    assert!(matches!(result, Err(ReportError::Vcs(actual)) if actual == error));
}
