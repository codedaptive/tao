// codechi:test rit
//! Unit tests for file_bytes_pick.rs: steps built in code, the file's bytes at each step and its parent from literal rows.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::file_bytes_pick::file_bytes_pick;
use report::Oid;

/// A step with an only parent or none, a merge or not.
fn step(merge: bool, has_parent: bool) -> CommitStep {
    let id = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let parent = has_parent.then(|| Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap());
    let (email, author) = ("ann@example.org".to_string(), "Ann <ann@example.org>".to_string());
    CommitStep { id, email, author, merge, parent, file: None, parent_file: None }
}

fn b(text: Option<&str>) -> Option<Vec<u8>> {
    text.map(|t| t.as_bytes().to_vec())
}

/// One step's file and its parent's.
fn pair(at: Option<&str>, parent: Option<&str>) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    (b(at), b(parent))
}

#[test]
fn file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file() {
    let old = Some("old");
    let new = Some("new");
    type Row = (&'static str, Vec<CommitStep>, Vec<(Option<Vec<u8>>, Option<Vec<u8>>)>, CommitPick);
    let rows: Vec<Row> = vec![
        ("no steps", vec![], vec![], CommitPick::NotCommitted),
        ("changed by the only step", vec![step(false, true)], vec![pair(new, old)], CommitPick::Made(0)),
        ("changed, then carried", vec![step(false, true), step(false, true)], vec![pair(new, old), pair(new, new)], CommitPick::Made(0)),
        (
            "changed twice: the newest",
            vec![step(false, true), step(false, true)],
            vec![pair(Some("mid"), old), pair(new, Some("mid"))],
            CommitPick::Made(1),
        ),
        ("deleted by the only step", vec![step(false, true)], vec![pair(None, old)], CommitPick::Made(0)),
        ("a step with no parent", vec![step(false, false)], vec![pair(new, None)], CommitPick::InMerge),
        ("changed in a merge", vec![step(true, false)], vec![pair(new, None)], CommitPick::InMerge),
        ("untouched by every step", vec![step(false, true)], vec![pair(old, old)], CommitPick::NotCommitted),
        (
            "changed and changed back: the newest change",
            vec![step(false, true), step(false, true)],
            vec![pair(new, old), pair(old, new)],
            CommitPick::Made(1),
        ),
    ];
    for (name, steps, bytes, expected) in rows {
        assert_eq!(file_bytes_pick(&steps, &b(old), &bytes), expected, "{name}");
    }
}
