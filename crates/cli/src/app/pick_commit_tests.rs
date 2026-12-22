// codechi:test rit
//! Unit tests for pick_commit.rs: steps built in code; `made` and `holds` read each step's email as its marks and check
//! that the index they are given is the step's own, which each step carries as its author.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::pick_commit::pick_commit;
use report::Oid;

/// Step `at` of a change, whose email carries its marks: `m` when it made the exception, `h` when it holds it.
fn step(at: usize, marks: &str, merge: bool) -> CommitStep {
    let id = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    CommitStep {
        id,
        email: marks.to_string(),
        author: at.to_string(),
        merge,
        parent: None,
        file: None,
        parent_file: None,
    }
}

#[test]
fn pick_commit_finds_the_newest_non_merge_step_that_made_it() {
    let rows: [(&str, Vec<CommitStep>, CommitPick); 8] = [
        ("no steps", vec![], CommitPick::NotCommitted),
        ("no step holds it", vec![step(0, "", false), step(1, "", false)], CommitPick::NotCommitted),
        ("the only step made it", vec![step(0, "mh", false)], CommitPick::Made(0)),
        ("made, then carried", vec![step(0, "mh", false), step(1, "h", false)], CommitPick::Made(0)),
        (
            "made twice: the newest",
            vec![step(0, "mh", false), step(1, "h", false), step(2, "mh", false)],
            CommitPick::Made(2),
        ),
        ("a merge made it after a plain commit", vec![step(0, "mh", false), step(1, "mh", true)], CommitPick::Made(0)),
        (
            "only a merge made it",
            vec![step(0, "", false), step(1, "mh", true), step(2, "h", false)],
            CommitPick::InMerge,
        ),
        ("held but made by none", vec![step(0, "h", false)], CommitPick::InMerge),
    ];
    for (name, steps, expected) in rows {
        let made = |i: usize, s: &CommitStep| {
            assert_eq!(s.author, i.to_string(), "{name}: made was given another step's index");
            s.email.contains('m')
        };
        let holds = |i: usize, s: &CommitStep| {
            assert_eq!(s.author, i.to_string(), "{name}: holds was given another step's index");
            s.email.contains('h')
        };
        assert_eq!(pick_commit(&steps, &made, &holds), expected, "{name}");
    }
}
