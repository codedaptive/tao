use ports::{Oid, Repo, RepoError};
use std::path::Path;

pub(super) fn check_read_no_follow(r: &impl Repo, place: &Path, repo: &Path, tip: &Oid, kinds: &Oid) {
    let sub = repo.join("sub");
    let upper = Oid(tip.0.to_ascii_uppercase());
    for (dir, revision, path, expected) in [
        (repo, kinds, "f.txt", Ok(Some(b"plain\n".to_vec()))),
        (repo, kinds, "-run", Ok(Some(b"#run\n".to_vec()))),
        (repo, kinds, "run.sh", Ok(Some(b"#!/bin/sh\n".to_vec()))),
        (repo, kinds, "dir/inner.txt", Ok(Some(b"inner\n".to_vec()))),
        (repo, kinds, "link", Ok(None)),
        (repo, kinds, "link/inner.txt", Ok(None)),
        (repo, kinds, "dir", Ok(None)),
        (repo, kinds, "sub", Ok(None)),
        (repo, kinds, "missing.txt", Ok(None)),
        (repo, tip, "a.txt", Ok(Some(b"one\ntwo\n".to_vec()))),
        (repo, &upper, "a.txt", Ok(Some(b"one\ntwo\n".to_vec()))),
        (&sub, kinds, "f.txt", Ok(Some(b"plain\n".to_vec()))),
        (&sub, kinds, "-run", Ok(Some(b"#run\n".to_vec()))),
        (&sub, kinds, "dir/inner.txt", Ok(Some(b"inner\n".to_vec()))),
        (&sub, kinds, "link", Ok(None)),
        (&sub, tip, "a.txt", Ok(Some(b"one\ntwo\n".to_vec()))),
    ] {
        assert_eq!(r.read_no_follow_at_revision(dir, revision, path), expected, "{dir:?} {revision:?}: {path}");
    }
    assert_eq!(
        r.file_bytes_at_revision(repo, &upper, "a.txt"),
        Ok(Some(b"one\ntwo\n".to_vec())),
        "upper-case tip: file_bytes_at_revision: a.txt"
    );
    for (dir, revision, bad) in [(place, kinds, false), (repo, &Oid("no-such".into()), true)] {
        let expected = r.file_bytes_at_revision(dir, revision, "f.txt");
        assert!(expected.is_err(), "file_bytes_at_revision: {dir:?} {revision:?}");
        if bad {
            assert!(matches!(&expected, Err(RepoError::Failed { .. })), "bad revision: {revision:?}");
        }
        for path in ["f.txt", "-run"] {
            assert_eq!(r.read_no_follow_at_revision(dir, revision, path), expected, "{dir:?} {revision:?}: {path}");
        }
    }
    let unknown = Oid("4".repeat(40));
    assert_eq!(
        r.file_bytes_at_revision(repo, &unknown, "f.txt"),
        Ok(None),
        "unknown full id: file_bytes_at_revision: f.txt"
    );
    for path in ["f.txt", "-run"] {
        assert_eq!(
            r.read_no_follow_at_revision(repo, &unknown, path),
            Ok(None),
            "unknown full id: read_no_follow_at_revision: {path}"
        );
    }
}
