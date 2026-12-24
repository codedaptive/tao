use super::{repo_contract_read_no_follow::check_read_no_follow, repo_contract_upper_case::check_upper_case, RepoScenario};
use ports::RevisionEntryKind::{ExecutableFile, File, Link, NestedRepository};
use ports::{
    AddedLines, ChangeKind, ChangedPath, ChangesSince, CommitSignature, LineRange, Oid, Person, Repo,
    RepoError, RevisionEntryKind, SignatureVerdict, WorkTreeState,
};
use std::path::{Path, PathBuf};

pub fn repo_contract<R: Repo>(make: impl FnOnce(&RepoScenario) -> (R, PathBuf)) {
    let scenario = RepoScenario {
        person: Person {
            name: "Tao Contract".into(),
            email: "contract@example.invalid".into(),
            date: "1700000000 +0000".into(),
        },
        base_files: vec![file(".gitignore", b"build/\n"), file("a.txt", b"one\n"), file("keep.txt", b"same\n")],
        base_message: "base\n".into(),
        tip_files: vec![
            file(".gitignore", b"build/\n"), file("a.txt", b"one\ntwo\n"),
            file("b.txt", b"new\n"), file("keep.txt", b"same\n"),
        ],
        tip_message: "tip\n".into(),
        kinds: vec![
            ("f.txt".into(), File, b"plain\n".to_vec()),
            ("-run".into(), File, b"#run\n".to_vec()),
            ("run.sh".into(), ExecutableFile, b"#!/bin/sh\n".to_vec()),
            ("dir/inner.txt".into(), File, b"inner\n".to_vec()),
            ("link".into(), Link, b"dir".to_vec()),
            ("sub".into(), NestedRepository, b"1234567890123456789012345678901234567890".to_vec()),
        ],
        kinds_message: "kinds\n".into(),
        work_files: vec![file("a.txt", b"one\ntwo\nthree\n")],
        untracked: vec![file("u.txt", b"u\n")],
        ignored: vec![file("build/x.o", b"x\n")],
    };
    let (r, place) = make(&scenario);
    assert!(
        place.is_absolute(),
        "the maker must hand back an absolute, resolved (canonical) folder"
    );
    let repo = place.join("repo");
    let copy = place.join("copy");
    assert_eq!(r.top(&repo), Ok(repo.clone()), "top of repo");
    assert_eq!(r.top(&place), Err(RepoError::NotAWorkingCopy), "outside repo");
    assert_eq!(r.top(&place.join("missing")), Err(RepoError::NotAWorkingCopy), "missing folder");
    let resolve = |name| match r.resolve_revision(&repo, name) {
        Ok(Some(id)) => id,
        other => panic!("resolve {name}: {other:?}"),
    };
    let base = resolve("base");
    let tip = resolve("HEAD");
    assert_ne!(base, tip, "base differs from HEAD");
    assert_eq!(r.resolve_revision(&repo, "no-such-branch"), Ok(None), "unknown branch");
    assert_eq!(r.commits_between(&repo, &base, &tip), Ok(vec![tip.clone()]), "base to HEAD");
    assert_eq!(r.commits_between(&repo, &tip, &tip), Ok(vec![]), "HEAD to itself");
    let details = r.commit_details(&repo, &tip).unwrap_or_else(|e| panic!("tip details: {e}"));
    assert_eq!(details.parents, [base.clone()], "tip parents");
    assert_eq!(details.author, scenario.person, "tip author");
    assert_eq!(details.committer, scenario.person, "tip committer");
    assert_eq!(details.message, "tip\n", "tip message");
    let root = r.commit_details(&repo, &base).unwrap_or_else(|e| panic!("base details: {e}"));
    assert!(root.parents.is_empty(), "base parents");
    assert_eq!(root.message, "base\n", "base message");
    assert_eq!(
        r.commit_signature(&repo, &tip),
        Ok(CommitSignature { verdict: SignatureVerdict::Unsigned, signer: None, key: None }),
        "unsigned tip"
    );
    assert_eq!(r.file_bytes_at_revision(&repo, &base, "a.txt"), Ok(Some(b"one\n".to_vec())), "base a.txt");
    assert_eq!(r.file_bytes_at_revision(&repo, &tip, "a.txt"), Ok(Some(b"one\ntwo\n".to_vec())), "tip a.txt");
    assert_eq!(r.file_bytes_at_revision(&repo, &base, "b.txt"), Ok(None), "base lacks b.txt");
    let kinds = resolve("kinds");
    check_read_no_follow(&r, &place, &repo, &tip, &kinds);
    check_upper_case(&r, &repo, &tip);
    check_changes(&r, &repo, &base, &tip);
    let entries = r.tracked_entries(&repo).unwrap_or_else(|e| panic!("repo tracked: {e}"));
    let mut paths = Vec::new();
    for entry in entries {
        assert_eq!(entry.kind, RevisionEntryKind::File, "kind of {:?}", entry.path);
        assert_eq!(entry.state, WorkTreeState::CheckedOut, "state of {:?}", entry.path);
        paths.push(entry.path);
    }
    paths.sort();
    assert_eq!(paths, [".gitignore", "a.txt", "b.txt", "keep.txt"].map(PathBuf::from), "repo tracked");
    assert_eq!(r.untracked_entries(&repo), Ok(scenario.untracked_paths()), "untracked");
    assert_eq!(r.ignored_folders(&repo), Ok(scenario.ignored_folders()), "ignored");
    assert_eq!(r.nested_repository_pins(&repo), Ok(vec![]), "no nested pins");
    assert_eq!(r.make_working_copy_at(&repo, &base, &copy), Ok(()), "create copy at base");
    assert_eq!(r.top(&copy), Ok(copy.clone()), "top of copy");
    let entries = r.tracked_entries(&copy).unwrap_or_else(|e| panic!("copy tracked: {e}"));
    let mut paths: Vec<_> = entries.into_iter().map(|entry| entry.path).collect();
    paths.sort();
    assert_eq!(paths, [".gitignore", "a.txt", "keep.txt"].map(PathBuf::from), "copy tracked");
    assert!(matches!(r.make_working_copy_at(&repo, &base, &copy), Err(RepoError::Failed { .. })), "duplicate copy");
    check_init(&r, &place, &repo, &tip);
}

fn check_init(r: &impl Repo, place: &Path, repo: &Path, tip: &Oid) {
    assert_eq!(r.init(repo), Ok(()), "init existing repo");
    assert_eq!(r.top(repo), Ok(repo.to_owned()), "existing top unchanged");
    assert_eq!(r.resolve_revision(repo, "HEAD"), Ok(Some(tip.clone())), "existing HEAD unchanged");

    let missing = place.join("missing");
    assert_eq!(r.init(&missing), Err(RepoError::NotAWorkingCopy), "init missing folder");
    assert_eq!(r.top(&missing), Err(RepoError::NotAWorkingCopy), "missing folder has no top");
    assert!(!missing.exists(), "init did not create missing folder");
    assert_eq!(r.init(&place.join("afile")), Err(RepoError::NotAWorkingCopy), "init file");

    let plain = place.join("plain");
    assert_eq!(r.top(&plain), Err(RepoError::NotAWorkingCopy), "plain folder before init");
    assert_eq!(r.init(&plain), Ok(()), "init plain folder");
    assert_eq!(r.top(&plain), Ok(plain), "plain folder becomes repo top");

    let sub = repo.join("sub");
    assert_eq!(r.top(&sub), Ok(repo.to_owned()), "subfolder starts in parent repo");
    assert_eq!(r.init(&sub), Ok(()), "init nested repo");
    assert_eq!(r.top(&sub), Ok(sub), "subfolder becomes nested repo top");
}

fn file(path: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    (path.into(), bytes.to_vec())
}

fn check_changes(r: &impl Repo, repo: &Path, base: &Oid, tip: &Oid) {
    for since in [ChangesSince::Revision(base.clone()), ChangesSince::LastRevision] {
        let mut changes = match r.changes(repo, &since) {
            Ok(Some(changes)) => changes,
            other => panic!("changes since {since:?}: {other:?}"),
        };
        changes.paths.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(changes.paths, [
            ChangedPath { path: "a.txt".into(), kind: ChangeKind::Changed },
            ChangedPath { path: "b.txt".into(), kind: ChangeKind::Added },
        ], "paths since {since:?}");
        assert!(changes.patch.is_some(), "patch since {since:?}");
    }
    assert_eq!(
        r.added_lines(repo, base, &["a.txt".into()]),
        Ok(vec![AddedLines { path: "a.txt".into(), lines: vec![LineRange { start: 2, end: 4 }] }]),
        "a.txt additions from base"
    );
    assert_eq!(
        r.added_lines(repo, tip, &[]),
        Ok(vec![AddedLines { path: "a.txt".into(), lines: vec![LineRange { start: 3, end: 4 }] }]),
        "all additions from tip"
    );
}
