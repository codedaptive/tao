// codechi:test zut
use super::build_report_with_no_files_checked;
use crate::{ApprovalCheck, Oid, ReportError, ReportPorts};
use ports::{ChangeKind, ChangedPath, Changes, ChangesSince, CommitDetails, Person, RepoError};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo, RepoCall};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, RuleOutcome, Severity};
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

#[test]
fn changed_finding_without_added_lines_is_listed_as_uncertain() {
    let top = PathBuf::from("repo");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    let repo = FakeRepo::new()
        .with_entries(id.clone(), details, vec![])
        .with_copy(top.clone(), id.clone(), vec![], vec![], vec![], vec![])
        .with_changes(&top, ChangesSince::Revision(id), Changes {
            paths: vec![ChangedPath { path: "a.rs".into(), kind: ChangeKind::Changed }], patch: None,
        });
    let mut rules = RuleFile::new(top.clone());
    rules.rules.push(Rule::new("r", Engine::Clippy, "lint"));
    rules.rules.push(Rule { severity: Severity::Watch, ..Rule::new("watch", Engine::Clippy, "lint") });
    rules.rules.push(Rule::new("out", Engine::Clippy, "lint"));
    let finding = Finding::new("r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("a.rs"), 1, None, "w", "f");
    let watch = Finding::new("watch", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("a.rs"), 1, None, "w", "f");
    let out = Finding::new("out", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("a.rs"), 1, None, "w", "f");
    let report = build_report_with_no_files_checked(
        &rules,
        vec![
            ("r".into(), RuleOutcome::Findings(vec![finding])),
            ("watch".into(), RuleOutcome::Findings(vec![watch])),
            ("out".into(), RuleOutcome::Findings(vec![out])),
        ],
        Some((&top, &Oid::parse(revision).unwrap())),
        vec![("out".into(), "nothing".into())],
        &ApprovalCheck::default(),
        &ReportPorts { repo: &repo, files: &FakeFiles::new().with_folder(&top), clock: &FakeClock::new(0) },
    ).unwrap();
    assert!(report.findings.is_empty());
    assert_eq!(report.counts.uncertain, 1);
    assert_eq!(report.uncertain, vec![crate::Uncertain {
        rule: "r".into(), engine: Engine::Clippy, path: RelPath::new("a.rs"),
        why: "git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change alone), so this rule's findings in it were dropped as on untouched lines".into(),
    }]);
}
