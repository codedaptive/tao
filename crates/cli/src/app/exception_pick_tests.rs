// codechi:test rit
//! Unit tests for exception_pick.rs: steps built in code with rule files holding exceptions.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::exception_pick::exception_pick;
use report::Oid;
use rules::{Exception, RuleFile};
use std::path::PathBuf;

/// The exception picked for.
fn ann() -> Exception {
    Exception::new("q", "a.py", "legacy", "Ann <ann@example.org>")
}

/// The same exception with another reason: not equal to `ann()`.
fn reworded() -> Exception {
    Exception::new("q", "a.py", "still legacy", "Ann <ann@example.org>")
}

fn file(exception: Option<Exception>) -> Option<RuleFile> {
    let mut rf = RuleFile::new(PathBuf::from("/repo"));
    rf.exceptions.extend(exception);
    Some(rf)
}

/// A step: its merge flag, and the exception its rule file and its parent's hold.
fn step(merge: bool, at: Option<Exception>, parent: Option<Exception>) -> CommitStep {
    let id = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let (email, author) = ("ann@example.org".to_string(), "Ann <ann@example.org>".to_string());
    CommitStep { id, email, author, merge, parent: None, file: file(at), parent_file: file(parent) }
}

#[test]
fn exception_pick_finds_the_newest_plain_commit_that_added_it() {
    let rows: Vec<(&str, Vec<CommitStep>, CommitPick)> = vec![
        ("no steps", vec![], CommitPick::NotCommitted),
        ("only another reason committed", vec![step(false, Some(reworded()), None)], CommitPick::NotCommitted),
        ("added by the only step", vec![step(false, Some(ann()), None)], CommitPick::Made(0)),
        ("added, then carried", vec![step(false, Some(ann()), None), step(false, Some(ann()), Some(ann()))], CommitPick::Made(0)),
        (
            "remade from another reason: the newest",
            vec![step(false, Some(ann()), None), step(false, Some(ann()), Some(reworded()))],
            CommitPick::Made(1),
        ),
        ("added in a merge", vec![step(true, Some(ann()), None)], CommitPick::InMerge),
        ("held, its parent holding it too", vec![step(false, Some(ann()), Some(ann()))], CommitPick::InMerge),
    ];
    for (name, steps, expected) in rows {
        assert_eq!(exception_pick(&ann(), &steps), expected, "{name}");
    }
}
