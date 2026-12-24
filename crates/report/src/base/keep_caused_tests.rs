// codechi:test zut
use crate::{Oid, ReportError, ReportPorts};
use ports::{CommitDetails, FileError, Person, RepoError, RevisionEntryKind};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo, FilesOp, RepoCall};
use rules::{Engine, Finding, Kind, RelPath, RuleFile, Severity};
use std::path::Path;

#[test]
fn keep_caused_reads_base_without_following_links() {
    let top = std::env::temp_dir().join("report-keep-caused-fake");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let base = Oid::parse(revision).unwrap();
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    for (name, kind, base_bytes, head_bytes, expected) in [
        ("link at the base reads empty", RevisionEntryKind::Link, &b"target.rs"[..], None, vec![]),
        ("file at the base is read", RevisionEntryKind::File, &b"same\n"[..], Some(&b"same\n"[..]), Vec::<&str>::new()),
    ] {
        let id = ports::Oid(revision.into());
        let repo = FakeRepo::new()
            .with_entries(id.clone(), details.clone(), vec![("link.rs".into(), kind, base_bytes.to_vec())])
            .with_copy(top.clone(), id, vec![], vec![], vec![], vec![]);
        let files = match head_bytes {
            Some(bytes) => FakeFiles::new().with_file(top.join("link.rs"), bytes),
            None => FakeFiles::new().with_link(top.join("link.rs"), "target.rs"),
        };
        let finding = Finding::new(
            "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("link.rs"),
            1, None, "violation", "fix",
        );
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.clone()), &top, &base, Path::new(""),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}

fn base_with_finding(top: &Path, bytes: &[u8]) -> (FakeRepo, Oid, Finding) {
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    let repo = FakeRepo::new()
        .with_commit(id.clone(), details, vec![("a.rs".into(), bytes.to_vec())])
        .with_copy(top.to_owned(), id, vec![], vec![], vec![], vec![]);
    let finding = Finding::new(
        "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("a.rs"),
        1, None, "violation", "fix",
    );
    (repo, Oid::parse(revision).unwrap(), finding)
}

#[test]
fn keep_caused_failed_base_read_is_vcs() {
    let top = Path::new("repo");
    let (repo, base, finding) = base_with_finding(top, b"same\n");
    let error = RepoError::Failed { message: "cannot read blob".into(), exit_status: Some(128) };
    let repo = repo.with_failure(RepoCall::ReadNoFollowAtRevision, error.clone());
    let files = FakeFiles::new().with_file(top.join("a.rs"), b"same\n");
    match super::keep_caused(
        vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, Path::new(""),
        &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
    ) {
        Err(ReportError::Vcs(actual)) => assert_eq!(actual, error),
        other => panic!("expected a base read error, got {other:?}"),
    }
}

#[test]
fn keep_caused_reads_an_unreadable_head_file_as_empty() {
    let top = Path::new("repo");
    for (base_bytes, expected) in [(&b""[..], vec![]), (&b"same\n"[..], vec!["a.rs"])] {
        let (repo, base, finding) = base_with_finding(top, base_bytes);
        let files = FakeFiles::new()
            .with_file(top.join("a.rs"), b"same\n")
            .with_failing_call(FilesOp::ReadNoFollow, 1, FileError::Other("permission denied".into()));
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, Path::new(""),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "base: {base_bytes:?}");
    }
}
