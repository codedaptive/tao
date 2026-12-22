// codechi:test rit
//! Unit tests for approval_check_at.rs, with git as closures: the base's rule file missing, not UTF-8, not TOML or a git
//! error; a rule file name starting with '-'; and a base `[approvals]` governing a change that brings one exception
//! made by an author who is not its approver. Rule files are literal TOML in /repo, the base `--base v1`.

use super::approval_check_at::approval_check_at;
use super::base_error::BaseError;
use super::commit_reads::CommitReads;
use crate::UsageError;
use ccvcslib::{CommitDetails, Person, Revision, VcsError, VcsFailure};
use report::{ApprovalCheck, Oid};
use rules::{ApprovalsBy, Date, Exception, Problem, RuleFile};
use std::cell::Cell;
use std::path::{Path, PathBuf};

const BASE: &str = "0123456789abcdef0123456789abcdef01234567";
const HEAD: &str = "c0ffee0123456789abcdef0123456789abcdef01";

const RULE: &str = "version = 1
[[rule]]
id = \"q\"
engine = \"ruff\"
check = \"F401\"
fix = \"Remove the import.\"
";

const APPROVALS: &str = "[approvals]\nby = \"author\"\n";

const EXCEPTION: &str = "[[exception]]
rule = \"q\"
path = \"a.py\"
reason = \"legacy\"
approved = \"Ann <ann@example.org>\"
expires = \"2099-12-31\"
";

/// What git holds as the base's rule file.
#[derive(Clone, Copy)]
enum Blob<'a> {
    Missing,
    Bytes(&'a [u8]),
    GitError,
}

fn boom() -> VcsError {
    VcsError::Failed(VcsFailure { message: "fatal: boom".into(), exit_status: Some(128) })
}

/// HEAD's one commit since the base: by Bob, its only parent the base.
fn details() -> CommitDetails {
    let person = Person { name: "Bob".into(), email: "bob@example.org".into(), date: "0 +0000".into() };
    CommitDetails {
        tree: Revision("4b825dc642cb6eb9a060e54bf8d69288fbee4904".into()),
        parents: vec![Revision(BASE.into())],
        author: person.clone(),
        committer: person,
        message: "add an exception\n".into(),
    }
}

fn usage(what: &str, fix: &str) -> BaseError {
    BaseError::Usage(UsageError { what: what.to_string(), fix: fix.to_string() })
}

/// The check of `path` against the base `v1`, the base's rule file `blob` and now's (and HEAD's) `now`; with whether
/// HEAD was asked for. A problem's toml words after `TOML syntax error` are cut off: they are the toml crate's.
fn check_at(path: &str, blob: Blob, now: &str) -> (Result<ApprovalCheck, BaseError>, bool) {
    let head_asked = Cell::new(false);
    let rev_parse = |folder: &Path, rev: &str| -> Result<Option<Oid>, VcsError> {
        assert_eq!((folder, rev), (Path::new("/repo"), "HEAD"));
        head_asked.set(true);
        Ok(Oid::parse(HEAD))
    };
    let blob_at = |folder: &Path, oid: &Oid, name: &str| -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!((folder, name), (Path::new("/repo"), "tao.toml"));
        match (oid.as_str(), blob) {
            (HEAD, _) => Ok(Some(now.as_bytes().to_vec())),
            (_, Blob::Missing) => Ok(None),
            (_, Blob::Bytes(bytes)) => Ok(Some(bytes.to_vec())),
            (_, Blob::GitError) => Err(boom()),
        }
    };
    let reads = CommitReads {
        commits_between: &|_, from, to| {
            assert_eq!((from.as_str(), to.as_str()), (BASE, HEAD));
            Ok(vec![Oid::parse(HEAD).unwrap()])
        },
        commit_details: &|_, _| Ok(details()),
        commit_signature: &|_, _| panic!("commit_signature must not be called under by = \"author\""),
        blob_at: &blob_at,
    };
    let now_rf = RuleFile::parse(now, Path::new("/repo")).unwrap();
    let base = Oid::parse(BASE).unwrap();
    let found = approval_check_at(&reads, &rev_parse, Path::new(path), &now_rf, &base, "v1").map_err(|e| match e {
        BaseError::Problems(label, problems) => BaseError::Problems(
            label,
            problems
                .into_iter()
                .map(|p| match p.what.split_once(": ") {
                    Some(("TOML syntax error", _)) => Problem { what: "TOML syntax error".to_string(), ..p },
                    _ => p,
                })
                .collect(),
        ),
        usage => usage,
    });
    (found, head_asked.get())
}

#[test]
fn approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions() {
    let brought = format!("{RULE}{APPROVALS}{EXCEPTION}");
    let base_approvals = format!("{RULE}{APPROVALS}");
    let new_approver = brought.replace("Ann <ann@example.org>", "Carol <carol@example.org>");
    let ann = Exception {
        expires: Date::parse("2099-12-31"),
        ..Exception::new("q", "a.py", "legacy", "Ann <ann@example.org>")
    };
    let git_fix = "Check that git runs here and that v1 and HEAD are commits of this repository.";
    let rows: [(&str, &str, Blob, &str, Result<ApprovalCheck, BaseError>, bool); 7] = [
        (
            "base file missing, no [approvals]",
            "/repo/tao.toml",
            Blob::Missing,
            RULE,
            Ok(ApprovalCheck::default()),
            false,
        ),
        (
            "base file not TOML",
            "/repo/tao.toml",
            Blob::Bytes(b"version = 1\nid = = 3\n"),
            RULE,
            Err(BaseError::Problems(
                PathBuf::from("/repo/tao.toml (at v1)"),
                vec![Problem {
                    line: 2,
                    col: 6,
                    what: "TOML syntax error".to_string(),
                    fix: "Correct the TOML syntax at this position.".to_string(),
                }],
            )),
            false,
        ),
        (
            "base not UTF-8",
            "/repo/tao.toml",
            Blob::Bytes(&[b'v', 0xff, 0xfe]),
            RULE,
            Err(usage(
                "tao.toml at base 'v1' is not UTF-8 text",
                "Pass a --base whose tao.toml is UTF-8 text, or leave --base out.",
            )),
            false,
        ),
        (
            "a -x.toml name",
            "/repo/-x.toml",
            Blob::Missing,
            RULE,
            Err(usage(
                "rule file name -x.toml starts with '-', which cctao cannot read at a --base revision",
                "Rename the rule file, or leave --base out.",
            )),
            false,
        ),
        (
            "blob_at's git error",
            "/repo/tao.toml",
            Blob::GitError,
            RULE,
            Err(usage("git could not check approvals against base 'v1': fatal: boom", git_fix)),
            false,
        ),
        (
            "base [approvals] by author, one exception brought by another author",
            "/repo/tao.toml",
            Blob::Bytes(base_approvals.as_bytes()),
            &brought,
            Ok(ApprovalCheck {
                by: Some(ApprovalsBy::Author),
                checked: true,
                unverified: vec![(
                    ann.clone(), "author bob@example.org is not the approver ann@example.org".to_string(),
                )],
            }),
            true,
        ),
        (
            "only the approver changed, by another author",
            "/repo/tao.toml",
            Blob::Bytes(brought.as_bytes()),
            &new_approver,
            Ok(ApprovalCheck {
                by: Some(ApprovalsBy::Author),
                checked: true,
                unverified: vec![(
                    Exception { approved: "Carol <carol@example.org>".to_string(), ..ann },
                    "author bob@example.org is not the approver carol@example.org".to_string(),
                )],
            }),
            true,
        ),
    ];
    for (name, path, blob, now, expected, head_asked) in rows {
        assert_eq!(check_at(path, blob, now), (expected, head_asked), "{name}");
    }
}
