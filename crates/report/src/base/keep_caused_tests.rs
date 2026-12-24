// codechi:test zut
use crate::{Oid, ReportError, ReportPorts};
use ports::{
    AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, CommitDetails, FileError, LineRange, Person,
    RepoError, RevisionEntryKind,
};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo, FilesOp, RepoCall};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, Severity, SETUP_VS_TESTS};
use std::path::Path;

const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn repo_at_base(top: &Path, entries: &[(&str, RevisionEntryKind, &[u8])]) -> (FakeRepo, Oid) {
    let id = ports::Oid(BASE.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    let entries = entries.iter().map(|(path, kind, bytes)| (path.to_string(), *kind, bytes.to_vec())).collect();
    let repo = FakeRepo::new()
        .with_entries(id.clone(), details, entries)
        .with_copy(top.to_owned(), id, vec![], vec![], vec![], vec![]);
    (repo, Oid::parse(BASE).unwrap())
}

fn finding(rule: &str, path: &str, line: u32) -> Finding {
    Finding::new(
        rule, (Engine::AstGrep, Kind::Quality, Severity::Error), RelPath::new(path),
        line, None, "violation", "fix",
    )
}

#[test]
fn keep_caused_reads_base_without_following_links() {
    let top = Path::new("repo");
    for (name, kind, base_bytes, head_bytes, expected) in [
        ("link at the base reads empty", RevisionEntryKind::Link, &b"target.rs"[..], None, vec![]),
        ("file at the base is read", RevisionEntryKind::File, &b"same\n"[..], Some(&b"same\n"[..]), Vec::<&str>::new()),
    ] {
        let (repo, base) = repo_at_base(top, &[("link.rs", kind, base_bytes)]);
        let files = match head_bytes {
            Some(bytes) => FakeFiles::new().with_file(top.join("link.rs"), bytes),
            None => FakeFiles::new().with_link(top.join("link.rs"), "target.rs"),
        };
        let finding = finding("r", "link.rs", 1);
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, Path::new(""),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}

#[test]
fn keep_caused_wires_renames_added_lines_change_rules_and_the_folder() {
    let top = Path::new("repo");
    let (repo, base) = repo_at_base(top, &[
        ("sub/a.rs", RevisionEntryKind::File, &b"line\n"[..]),
        ("sub/old.rs", RevisionEntryKind::File, &b"line\n"[..]),
    ]);
    let repo = repo
        .with_changes(top, ChangesSince::Revision(ports::Oid(BASE.into())), Changes {
            paths: vec![ChangedPath {
                path: "sub/new.rs".into(), kind: ChangeKind::Renamed { from: "sub/old.rs".into() },
            }],
            patch: None,
        })
        .with_added_lines(top, ports::Oid(BASE.into()), vec![AddedLines {
            path: "sub/a.rs".into(), lines: vec![LineRange { start: 1, end: 2 }],
        }]);
    let mut count_rule = Rule::new("count", Engine::AstGrep, "lint");
    count_rule.params.insert("count".into(), SETUP_VS_TESTS.into());
    let mut rules = RuleFile::new(top.join("sub"));
    rules.rules.push(count_rule);
    let moved = || FakeFiles::new().with_file("repo/sub/new.rs", b"line\n");
    for (name, files, head, at_base, expected) in [
        (
            "rename whose old path is gone",
            moved(),
            vec![finding("r", "new.rs", 1)],
            finding("r", "old.rs", 1),
            vec![],
        ),
        (
            "rename whose old path is still a file",
            moved().with_file("repo/sub/old.rs", b"line\n"),
            vec![finding("r", "new.rs", 1)],
            finding("r", "old.rs", 1),
            vec![("new.rs", Some(1))],
        ),
        (
            "rename whose old path is a link",
            moved().with_link("repo/sub/old.rs", "new.rs"),
            vec![finding("r", "new.rs", 1)],
            finding("r", "old.rs", 1),
            vec![("new.rs", Some(1))],
        ),
        (
            "rename whose old path gives another error",
            moved().with_failing_call(FilesOp::ReadNoFollow, 1, FileError::Other("permission denied".into())),
            vec![finding("r", "new.rs", 1)],
            finding("r", "old.rs", 1),
            vec![("new.rs", Some(1))],
        ),
        (
            "an added line decides which same-key finding is new",
            FakeFiles::new().with_file("repo/sub/a.rs", b"line\nline\n"),
            vec![finding("r", "a.rs", 1), finding("r", "a.rs", 2)],
            finding("r", "a.rs", 1),
            vec![("a.rs", Some(1))],
        ),
        (
            "a count-mode rule keeps its finding as it comes",
            FakeFiles::new().with_file("repo/sub/a.rs", b"line\n"),
            vec![finding("count", "a.rs", 1)],
            finding("count", "a.rs", 1),
            vec![("a.rs", Some(1))],
        ),
    ] {
        let kept = super::keep_caused(
            head, &[at_base], &rules, top, &base, Path::new("sub"),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let places: Vec<_> = kept.iter().map(|f| (f.path.as_str(), f.line())).collect();
        assert_eq!(places, expected, "{name}");
    }
}

#[test]
fn keep_caused_failed_base_read_is_vcs() {
    let top = Path::new("repo");
    let (repo, base) = repo_at_base(top, &[("a.rs", RevisionEntryKind::File, &b"same\n"[..])]);
    let error = RepoError::Failed { message: "cannot read blob".into(), exit_status: Some(128) };
    let repo = repo.with_failure(RepoCall::ReadNoFollowAtRevision, error.clone());
    let files = FakeFiles::new().with_file(top.join("a.rs"), b"same\n");
    let finding = finding("r", "a.rs", 1);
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
        let (repo, base) = repo_at_base(top, &[("a.rs", RevisionEntryKind::File, base_bytes)]);
        let files = FakeFiles::new()
            .with_file(top.join("a.rs"), b"same\n")
            .with_failing_call(FilesOp::ReadNoFollow, 1, FileError::Other("permission denied".into()));
        let finding = finding("r", "a.rs", 1);
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, Path::new(""),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, expected, "base: {base_bytes:?}");
    }
}

#[cfg(unix)]
#[test]
fn keep_caused_keeps_a_finding_new_when_its_base_path_is_not_utf8_without_asking_the_repo() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let top = Path::new("repo");
    let folder = Path::new(OsStr::from_bytes(b"bad\xff"));
    let (repo, base) = repo_at_base(top, &[]);
    let repo = repo.with_failure(
        RepoCall::ReadNoFollowAtRevision,
        RepoError::Failed { message: "cannot read blob".into(), exit_status: Some(128) },
    );
    let files = FakeFiles::new().with_file(top.join(folder).join("a.rs"), b"same\n");
    let finding = finding("r", "a.rs", 1);
    let kept = super::keep_caused(
        vec![finding.clone()], &[finding], &RuleFile::new(top.join(folder)), top, &base, folder,
        &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
    ).unwrap();
    let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["a.rs"]);
}

#[test]
fn keep_caused_reads_a_finding_path_outside_the_top_as_empty() {
    let top = Path::new("repo");
    for (path, outside_file) in [("../x", "x"), ("/etc/x", "/etc/x")] {
        let (repo, base) = repo_at_base(top, &[]);
        let repo = repo.with_failure(
            RepoCall::ReadNoFollowAtRevision,
            RepoError::Failed { message: "cannot read blob".into(), exit_status: Some(128) },
        );
        let files = FakeFiles::new().with_folder(top).with_file(outside_file, b"head\n");
        let finding = finding("r", path, 1);
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, Path::new(""),
            &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, Vec::<&str>::new(), "{path}");
    }
}
