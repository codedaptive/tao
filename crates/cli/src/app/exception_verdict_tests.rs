// codechi:test rit
//! Unit tests for exception_verdict.rs: steps built in code with rule files holding exceptions, and a closure for the
//! signature that records which commits it was asked of. Which step is picked is exception_pick_tests.rs's.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::exception_verdict::exception_verdict;
use ccvcslib::{CommitSignature, SignatureVerdict, VcsError};
use report::Oid;
use rules::{ApprovalsBy, Exception, RuleFile};
use std::cell::RefCell;
use std::path::PathBuf;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// The exception checked: approved by Ann.
fn ann() -> Exception {
    Exception::new("q", "a.py", "legacy", "Ann <ann@example.org>")
}

fn file(exception: Option<Exception>) -> Option<RuleFile> {
    let mut rf = RuleFile::new(PathBuf::from("/repo"));
    rf.exceptions.extend(exception);
    Some(rf)
}

/// A step: its id, author email, merge flag, and the exception its rule file and its parent's hold.
fn step(id: &str, email: &str, merge: bool, at: Option<Exception>, parent: Option<Exception>) -> CommitStep {
    let id = Oid::parse(id).unwrap();
    let author = format!("Someone <{email}>");
    CommitStep { id, email: email.to_string(), author, merge, parent: None, file: file(at), parent_file: file(parent) }
}

fn good(signer: &str) -> Result<CommitSignature, VcsError> {
    Ok(CommitSignature { verdict: SignatureVerdict::Good, signer: Some(signer.to_string()), key: None })
}

type Row = (&'static str, ApprovalsBy, Exception, Vec<CommitStep>, Result<CommitSignature, VcsError>);

#[test]
fn exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver() {
    use ApprovalsBy::{Author, Signature};
    let unsigned = || Ok(CommitSignature { verdict: SignatureVerdict::Unsigned, signer: None, key: None });
    let rows: Vec<(Row, Result<(CommitPick, Option<&str>), &str>, Vec<&str>)> = vec![
        (("no steps", Author, ann(), vec![], unsigned()), Ok((CommitPick::NotCommitted, Some("not committed"))), vec![]),
        (
            ("made by the approver", Author, ann(), vec![step(A, "ANN@example.org", false, Some(ann()), None)], unsigned()),
            Ok((CommitPick::Made(0), None)),
            vec![],
        ),
        (
            ("made by another author", Author, ann(), vec![step(A, "bob@example.org", false, Some(ann()), None)], unsigned()),
            Ok((CommitPick::Made(0), Some("author bob@example.org is not the approver ann@example.org"))),
            vec![],
        ),
        (
            ("made in a merge", Author, ann(), vec![step(A, "ann@example.org", true, Some(ann()), None)], unsigned()),
            Ok((CommitPick::InMerge, Some("made in a merge"))),
            vec![],
        ),
        (
            (
                "approved names no email",
                Signature,
                Exception::new("q", "a.py", "legacy", "Ann"),
                vec![step(A, "ann@example.org", false, Some(Exception::new("q", "a.py", "legacy", "Ann")), None)],
                good("ann@example.org"),
            ),
            Ok((CommitPick::Made(0), Some("approved names no email"))),
            vec![],
        ),
        (
            ("signed by the approver", Signature, ann(), vec![step(A, "bob@example.org", false, Some(ann()), None)], good("Ann <ann@example.org>")),
            Ok((CommitPick::Made(0), None)),
            vec![A],
        ),
        (
            ("unsigned", Signature, ann(), vec![step(A, "ann@example.org", false, None, None), step(B, "ann@example.org", false, Some(ann()), None)], unsigned()),
            Ok((CommitPick::Made(1), Some("no good signature"))),
            vec![B],
        ),
        (
            ("not committed asks no signature", Signature, ann(), vec![step(A, "ann@example.org", false, None, None)], good("ann@example.org")),
            Ok((CommitPick::NotCommitted, Some("not committed"))),
            vec![],
        ),
        (
            ("the signature cannot be read", Signature, ann(), vec![step(A, "ann@example.org", false, Some(ann()), None)], Err(VcsError::Unavailable)),
            Err("Unavailable"),
            vec![A],
        ),
    ];
    for ((name, by, exception, steps, answer), expected, asked) in rows {
        let seen = RefCell::new(Vec::new());
        let answer = RefCell::new(Some(answer));
        let signature = |id: &Oid| {
            seen.borrow_mut().push(id.as_str().to_string());
            answer.borrow_mut().take().unwrap_or(Err(VcsError::Unavailable))
        };
        let got = exception_verdict(by, &exception, &steps, &signature);
        let got = match &got {
            Ok((pick, why)) => Ok((*pick, why.as_deref())),
            Err(e) => Err(format!("{e:?}")),
        };
        assert_eq!(got, expected.map_err(str::to_string), "{name}");
        assert_eq!(*seen.borrow(), asked, "{name}");
    }
}
