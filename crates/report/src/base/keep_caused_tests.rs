// codechi:test zut
use crate::{Oid, ReportError, ReportPorts};
use ports::{
    AddedLines, ChangeKind, ChangedPath, Changes, ChangesSince, CommitDetails, CommitSignature, FileError, NestedPin,
    Person, Repo, RepoError, RevisionEntryKind, TrackedEntry,
};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo, FilesOp, RepoCall};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, Severity};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct ReadCountingRepo<'a> {
    inner: &'a FakeRepo,
    paths: RefCell<Vec<String>>,
}

impl Repo for ReadCountingRepo<'_> {
    fn init(&self, folder: &Path) -> Result<(), RepoError> {
        self.inner.init(folder)
    }

    fn top(&self, dir: &Path) -> Result<PathBuf, RepoError> {
        self.inner.top(dir)
    }

    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<ports::Oid>, RepoError> {
        self.inner.resolve_revision(dir, name)
    }

    fn commits_between(&self, dir: &Path, base: &ports::Oid, tip: &ports::Oid) -> Result<Vec<ports::Oid>, RepoError> {
        self.inner.commits_between(dir, base, tip)
    }

    fn commit_details(&self, dir: &Path, commit: &ports::Oid) -> Result<CommitDetails, RepoError> {
        self.inner.commit_details(dir, commit)
    }

    fn commit_signature(&self, dir: &Path, commit: &ports::Oid) -> Result<CommitSignature, RepoError> {
        self.inner.commit_signature(dir, commit)
    }

    fn file_bytes_at_revision(&self, dir: &Path, revision: &ports::Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.inner.file_bytes_at_revision(dir, revision, path)
    }

    fn read_no_follow_at_revision(&self, dir: &Path, revision: &ports::Oid, path: &str) -> Result<Option<Vec<u8>>, RepoError> {
        self.paths.borrow_mut().push(path.to_string());
        self.inner.read_no_follow_at_revision(dir, revision, path)
    }

    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, RepoError> {
        self.inner.changes(dir, since)
    }

    fn added_lines(&self, dir: &Path, base: &ports::Oid, paths: &[String]) -> Result<Vec<AddedLines>, RepoError> {
        self.inner.added_lines(dir, base, paths)
    }

    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, RepoError> {
        self.inner.tracked_entries(dir)
    }

    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, RepoError> {
        self.inner.untracked_entries(dir)
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, RepoError> {
        self.inner.ignored_folders(dir)
    }

    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, RepoError> {
        self.inner.nested_repository_pins(dir)
    }

    fn make_working_copy_at(&self, dir: &Path, revision: &ports::Oid, into: &Path) -> Result<(), RepoError> {
        self.inner.make_working_copy_at(dir, revision, into)
    }
}

#[test]
fn keep_caused_reads_only_base_files_a_head_finding_can_meet() {
    let top = Path::new("repo");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let base_commit = Oid::parse(revision).unwrap();
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    let finding = |rule: &str, engine: Engine, path: &str, line: u32| Finding::new(
        rule, (engine, Kind::Quality, Severity::Error), RelPath::new(path), line, None, "violation", "fix",
    );
    let mut rules = RuleFile::new(top.to_owned());
    let mut change_rule = Rule::new("change", Engine::AstGrep, "lint");
    change_rule.params.insert("count".into(), rules::SETUP_VS_TESTS.into());
    rules.rules.push(change_rule);
    let rows = [
        (
            "one read per needed file",
            vec![finding("r", Engine::Clippy, "a.rs", 1), finding("r", Engine::Clippy, "a.rs", 2)],
            vec![finding("r", Engine::Clippy, "a.rs", 1), finding("r", Engine::Clippy, "a.rs", 2)],
            false, vec!["a.rs"], vec![],
        ),
        (
            "git change finding",
            vec![finding("r", Engine::Clippy, "a.rs", 1)],
            vec![finding("git", Engine::Git, "g.rs", 1), finding("r", Engine::Clippy, "a.rs", 1)],
            false, vec!["a.rs"], vec![],
        ),
        (
            "change rule id",
            vec![finding("change", Engine::AstGrep, "c.rs", 1)],
            vec![finding("change", Engine::AstGrep, "c.rs", 1)],
            false, vec![], vec!["c.rs"],
        ),
        (
            "unmatched pair",
            vec![finding("r", Engine::Clippy, "a.rs", 1)],
            vec![finding("r", Engine::Clippy, "b.rs", 1)],
            false, vec![], vec!["a.rs"],
        ),
        (
            "renamed base path meets a head finding",
            vec![finding("r", Engine::Clippy, "new.rs", 1)],
            vec![finding("r", Engine::Clippy, "old.rs", 1)],
            true, vec!["old.rs"], vec![],
        ),
    ];
    let mut failed = Vec::new();
    for (name, head, base, rename, expected_reads, expected_kept) in rows {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = FakeRepo::new()
                .with_commit(id.clone(), details.clone(), ["a.rs", "b.rs", "c.rs", "g.rs", "old.rs"]
                    .into_iter().map(|path| (path.into(), b"same\nsame\n".to_vec())).collect())
                .with_copy(top.to_owned(), id.clone(), vec![], vec![], vec![], vec![]);
            let repo = if rename {
                repo.with_changes(top, ChangesSince::Revision(id.clone()), Changes {
                    paths: vec![ChangedPath { path: "new.rs".into(), kind: ChangeKind::Renamed { from: "old.rs".into() } }],
                    patch: None,
                })
            } else {
                repo
            };
            let counting = ReadCountingRepo { inner: &repo, paths: RefCell::new(Vec::new()) };
            let files = FakeFiles::new()
                .with_file(top.join("a.rs"), b"same\nsame\n")
                .with_file(top.join("c.rs"), b"same\nsame\n")
                .with_file(top.join("new.rs"), b"same\nsame\n");
            let kept = super::keep_caused(
                head, &base, &rules, top, &base_commit, Path::new(""),
                &ReportPorts { repo: &counting, files: &files, clock: &FakeClock::new(0) },
            ).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            assert_eq!(*counting.paths.borrow(), expected_reads, "{name}: reads");
            assert_eq!(kept.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), expected_kept, "{name}: kept");
        }));
        if outcome.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn keep_caused_skips_a_failed_base_read_no_head_finding_can_meet() {
    let top = Path::new("repo");
    let (repo, base, head) = base_with_finding(top, b"same\n");
    let base_finding = Finding::new(
        "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("b.rs"),
        1, None, "violation", "fix",
    );
    let repo = repo.with_failure(
        RepoCall::ReadNoFollowAtRevision,
        RepoError::Failed { message: "cannot read blob".into(), exit_status: Some(128) },
    );
    let files = FakeFiles::new().with_file(top.join("a.rs"), b"same\n");
    let kept = super::keep_caused(
        vec![head], &[base_finding], &RuleFile::new(top.to_owned()), top, &base, Path::new(""),
        &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
    ).unwrap();
    assert_eq!(kept.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), vec!["a.rs"]);
}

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

#[cfg(unix)]
#[test]
fn keep_caused_does_not_ask_the_repo_for_a_base_path_that_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let top = Path::new("repo");
    let (repo, base, finding) = base_with_finding(top, b"same\n");
    let repo = repo.with_failure(
        RepoCall::ReadNoFollowAtRevision,
        RepoError::Failed { message: "cannot read blob".into(), exit_status: Some(128) },
    );
    let files = FakeFiles::new();
    let folder = Path::new(OsStr::from_bytes(b"bad\xff"));
    let kept = super::keep_caused(
        vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, folder,
        &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
    ).unwrap();
    assert!(kept.is_empty(), "{kept:?}");
}

#[test]
fn keep_caused_reads_a_finding_path_outside_the_top_as_empty() {
    let top = Path::new("repo");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    for (path, outside_file, base_entry) in [("../x", "x", "x"), ("/etc/x", "/etc/x", "etc/x")] {
        let repo = FakeRepo::new()
            .with_commit(id.clone(), details.clone(), vec![(base_entry.into(), b"base\n".to_vec())])
            .with_copy(top.to_owned(), id.clone(), vec![], vec![], vec![], vec![]);
        let files = FakeFiles::new().with_folder(top).with_file(outside_file, b"head\n");
        let finding = Finding::new(
            "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new(path),
            1, None, "violation", "fix",
        );
        let kept = super::keep_caused(
            vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &Oid::parse(revision).unwrap(),
            Path::new(""), &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
        ).unwrap();
        let paths: Vec<_> = kept.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, Vec::<&str>::new(), "{path}");
    }
}
