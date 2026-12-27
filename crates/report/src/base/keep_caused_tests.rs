// codechi:test zut
use crate::{Oid, ReportError, ReportPorts};
use ports::{
    ChangeKind, ChangedPath, Changes, ChangesSince, CommitDetails, FileError, Person, RepoError, RevisionEntryKind,
};
use ports_fakes::{FakeClock, FakeFiles, FakeRepo, FilesOp, RepoCall};
use rules::{Engine, Finding, Kind, RelPath, Rule, RuleFile, Severity};
use std::path::Path;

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
            false, 1, vec![],
        ),
        (
            "git change finding",
            vec![finding("r", Engine::Clippy, "a.rs", 1)],
            vec![finding("git", Engine::Git, "g.rs", 1), finding("r", Engine::Clippy, "a.rs", 1)],
            false, 1, vec![],
        ),
        (
            "change rule id",
            vec![finding("change", Engine::AstGrep, "c.rs", 1)],
            vec![finding("change", Engine::AstGrep, "c.rs", 1)],
            false, 0, vec!["c.rs"],
        ),
        (
            "unmatched pair",
            vec![finding("r", Engine::Clippy, "a.rs", 1)],
            vec![finding("r", Engine::Clippy, "b.rs", 1)],
            false, 0, vec!["a.rs"],
        ),
        (
            "renamed base path meets a head finding",
            vec![finding("r", Engine::Clippy, "new.rs", 1)],
            vec![finding("r", Engine::Clippy, "old.rs", 1)],
            true, 1, vec![],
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
            } else if expected_reads == 1 {
                repo.with_changes(top, ChangesSince::Revision(id.clone()), Changes {
                    paths: vec![ChangedPath { path: "a.rs".into(), kind: ChangeKind::Changed }],
                    patch: None,
                })
            } else {
                repo
            };
            let files = FakeFiles::new()
                .with_file(top.join("a.rs"), b"same\nsame\n")
                .with_file(top.join("c.rs"), b"same\nsame\n")
                .with_file(top.join("new.rs"), b"same\nsame\n");
            let kept = super::keep_caused(
                head, &base, &rules, top, &base_commit, Path::new(""),
                &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
            ).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            assert_eq!(repo.calls(RepoCall::ReadNoFollowAtRevision), expected_reads, "{name}: reads");
            assert_eq!(kept.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), expected_kept, "{name}: kept");
        }));
        if outcome.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn keep_caused_report_is_unchanged_for_mixed_changed_and_unchanged_paths() {
    let top = Path::new("repo");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    let repo = FakeRepo::new()
        .with_commit(id.clone(), details, vec![
            ("same.rs".into(), b"same\n".to_vec()),
            ("new.rs".into(), b"old\nnew\n".to_vec()),
            ("changed.rs".into(), b"old\n".to_vec()),
            ("matched.rs".into(), b"same\n".to_vec()),
            ("old.rs".into(), b"renamed\n".to_vec()),
        ])
        .with_copy(top.to_owned(), id.clone(), vec![], vec![], vec![], vec![])
        .with_changes(top, ChangesSince::Revision(id), Changes {
            paths: vec![
                ChangedPath { path: "changed.rs".into(), kind: ChangeKind::Changed },
                ChangedPath { path: "matched.rs".into(), kind: ChangeKind::Changed },
                ChangedPath { path: "moved.rs".into(), kind: ChangeKind::Renamed { from: "old.rs".into() } },
            ],
            patch: None,
        });
    let files = FakeFiles::new()
        .with_file(top.join("same.rs"), b"same\n")
        .with_file(top.join("new.rs"), b"old\nnew\n")
        .with_file(top.join("changed.rs"), b"changed\n")
        .with_file(top.join("matched.rs"), b"same\n")
        .with_file(top.join("moved.rs"), b"renamed\n");
    let finding = |path: &str, line: u32| Finding::new(
        "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new(path), line, None, "violation", "fix",
    );
    let head = vec![finding("same.rs", 1), finding("new.rs", 2), finding("changed.rs", 1),
        finding("matched.rs", 1), finding("moved.rs", 1)];
    let base = vec![finding("same.rs", 1), finding("new.rs", 1), finding("changed.rs", 1),
        finding("matched.rs", 1), finding("old.rs", 1)];
    let kept = super::keep_caused(
        head, &base, &RuleFile::new(top.to_owned()), top, &Oid::parse(revision).unwrap(), Path::new(""),
        &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
    ).unwrap();
    assert_eq!(kept.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), vec!["new.rs", "changed.rs"]);
}

#[test]
fn keep_caused_reads_the_base_only_for_changed_paths() {
    let top = Path::new("repo");
    let revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let id = ports::Oid(revision.into());
    let person = Person { name: "A".into(), email: "a@example.invalid".into(), date: "1700000000 +0000".into() };
    let details = CommitDetails {
        tree: ports::Oid("tree".into()), parents: vec![], author: person.clone(),
        committer: person, message: "base".into(),
    };
    enum Head {
        File,
        LinkedFolder,
        LinkedFile,
        Missing,
    }
    let rows = [
        ("unchanged", "a.rs", "a.rs", None, Head::File, false, 0, vec![]),
        ("changed", "a.rs", "a.rs", Some(ChangedPath { path: "a.rs".into(), kind: ChangeKind::Changed }), Head::File, false, 1, vec!["a.rs"]),
        ("changed ancestor", "dir/f.rs", "dir/f.rs", Some(ChangedPath { path: "dir".into(), kind: ChangeKind::Changed }), Head::File, false, 1, vec!["dir/f.rs"]),
        ("changed distant ancestor", "dir/sub/g.rs", "dir/sub/g.rs", Some(ChangedPath { path: "dir".into(), kind: ChangeKind::Changed }), Head::File, false, 1, vec!["dir/sub/g.rs"]),
        ("not a component prefix", "dir2/f.rs", "dir2/f.rs", Some(ChangedPath { path: "dir".into(), kind: ChangeKind::Changed }), Head::File, false, 0, vec![]),
        ("not an ancestor", "di", "di", Some(ChangedPath { path: "dir".into(), kind: ChangeKind::Changed }), Head::File, false, 0, vec![]),
        ("added", "a.rs", "a.rs", Some(ChangedPath { path: "a.rs".into(), kind: ChangeKind::Added }), Head::File, false, 1, vec!["a.rs"]),
        ("deleted", "a.rs", "a.rs", Some(ChangedPath { path: "a.rs".into(), kind: ChangeKind::Deleted }), Head::File, false, 1, vec!["a.rs"]),
        ("renamed ancestor from", "old/f.rs", "old/f.rs", Some(ChangedPath { path: "new".into(), kind: ChangeKind::Renamed { from: "old".into() } }), Head::File, false, 1, vec!["old/f.rs"]),
        ("renamed from", "old.rs", "new.rs", Some(ChangedPath { path: "new.rs".into(), kind: ChangeKind::Renamed { from: "old.rs".into() } }), Head::File, false, 1, vec!["new.rs"]),
        ("failed head read", "a.rs", "a.rs", None, Head::File, true, 0, vec![]),
        ("linked folder on the way", "dir/f.rs", "dir/f.rs", None, Head::LinkedFolder, false, 1, vec!["dir/f.rs"]),
        ("linked file", "a.rs", "a.rs", None, Head::LinkedFile, false, 1, vec!["a.rs"]),
        ("missing head file", "a.rs", "a.rs", None, Head::Missing, false, 0, vec![]),
    ];
    let mut failed = Vec::new();
    for (name, base_path, head_path, change, head_setup, fail_head, reads, expected) in rows {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = FakeRepo::new()
                .with_commit(id.clone(), details.clone(), vec![(base_path.into(), b"base\n".to_vec())])
                .with_copy(top.to_owned(), id.clone(), vec![], vec![], vec![], vec![])
                .with_changes(top, ChangesSince::Revision(id.clone()), Changes {
                    paths: change.into_iter().collect(), patch: None,
                });
            let files = match head_setup {
                Head::File => FakeFiles::new().with_file(top.join(head_path), b"head\n"),
                Head::LinkedFolder => FakeFiles::new()
                    .with_link(top.join("dir"), "real")
                    .with_file(top.join("real/f.rs"), b"base\n"),
                Head::LinkedFile => FakeFiles::new()
                    .with_link(top.join("a.rs"), "target.rs")
                    .with_file(top.join("target.rs"), b"base\n"),
                Head::Missing => FakeFiles::new(),
            };
            let files = if fail_head {
                files.with_failing_call(FilesOp::ReadNoFollow, 1, FileError::Other("permission denied".into()))
            } else {
                files
            };
            let finding = |path: &str| Finding::new(
                "r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new(path), 1, None, "violation", "fix",
            );
            let kept = super::keep_caused(
                vec![finding(head_path)], &[finding(base_path)], &RuleFile::new(top.to_owned()), top,
                &Oid::parse(revision).unwrap(), Path::new(""),
                &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
            ).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            assert_eq!(repo.calls(RepoCall::ReadNoFollowAtRevision), reads, "{name}: reads");
            assert_eq!(kept.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), expected, "{name}: kept");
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
    assert_eq!(repo.calls(RepoCall::ReadNoFollowAtRevision), 0);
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
            .with_copy(top.clone(), id.clone(), vec![], vec![], vec![], vec![])
            .with_changes(&top, ChangesSince::Revision(id), Changes {
                paths: vec![ChangedPath { path: "link.rs".into(), kind: ChangeKind::Changed }],
                patch: None,
            });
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
    let repo = repo.with_changes(top, ChangesSince::Revision(ports::Oid(base.as_str().into())), Changes {
        paths: vec![ChangedPath { path: "a.rs".into(), kind: ChangeKind::Changed }],
        patch: None,
    }).with_failure(RepoCall::ReadNoFollowAtRevision, error.clone());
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
    for (base_bytes, expected) in [(&b""[..], Vec::<&str>::new()), (&b"same\n"[..], vec![])] {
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
    let folder = Path::new(OsStr::from_bytes(b"bad\xff"));
    let files = FakeFiles::new().with_file(top.join(folder).join("a.rs"), b"same\n");
    let kept = super::keep_caused(
        vec![finding.clone()], &[finding], &RuleFile::new(top.to_owned()), top, &base, folder,
        &ReportPorts { repo: &repo, files: &files, clock: &FakeClock::new(0) },
    ).unwrap();
    assert_eq!(kept.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), Vec::<&str>::new());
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
        assert_eq!(repo.calls(RepoCall::ReadNoFollowAtRevision), 0, "{path}: reads");
    }
}
