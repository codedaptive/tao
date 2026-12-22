// codechi:test rit
//! Unit tests for who_of.rs: two steps built in code, each pick in turn.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::who_of::who_of;
use crate::Who;
use report::Oid;

fn step(id: &str, author: &str) -> CommitStep {
    CommitStep {
        id: Oid::parse(id).unwrap(),
        email: String::new(),
        author: author.to_string(),
        merge: false,
        parent: None,
        file: None,
        parent_file: None,
    }
}

#[test]
fn who_of_names_the_picked_commit_or_says_why_not() {
    let steps = [
        step("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "Ana <ana@example.com>"),
        step("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "Ben <BEN@example.com>"),
    ];
    let who = |commit: &str, author: &str| Some(Who { commit: commit.to_string(), author: author.to_string() });
    let rows: [(CommitPick, (Option<Who>, Option<&str>)); 4] = [
        (CommitPick::Made(0), (who("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "Ana <ana@example.com>"), None)),
        (CommitPick::Made(1), (who("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "Ben <BEN@example.com>"), None)),
        (CommitPick::InMerge, (None, Some("made across several commits or in a merge"))),
        (CommitPick::NotCommitted, (None, Some("not committed"))),
    ];
    for (pick, (who, why)) in rows {
        assert_eq!(who_of(pick, &steps), (who, why.map(str::to_string)), "{pick:?}");
    }
}
