// codechi:test rit
//! Unit tests for rule_file_pick.rs: steps built in code with rule files parsed from literal TOML, one rule whose severity
//! moves.

use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::rule_file_pick::rule_file_pick;
use report::Oid;
use rules::{Loosening, LooseningKind, RuleFile};
use std::path::Path;

/// The rule file with rule `r` at `severity`.
fn file(severity: &str) -> RuleFile {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"E1\"\nseverity = \"{severity}\"\nfix = \"fix\"\n"
    );
    RuleFile::parse(&text, Path::new("/repo")).unwrap()
}

/// A step: its merge flag, and the severity of `r` in its rule file and its parent's (None: no rule file there).
fn step(merge: bool, at: Option<&str>, parent: Option<&str>) -> CommitStep {
    let id = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let (email, author) = ("ann@example.org".to_string(), "Ann <ann@example.org>".to_string());
    CommitStep { id, email, author, merge, parent: None, file: at.map(file), parent_file: parent.map(file) }
}

#[test]
fn rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it() {
    // The loosening asked about: `r` lowered from error to warning since the base.
    let lowered = Loosening {
        kind: LooseningKind::SeverityLowered,
        about: "r".to_string(),
        before: Some("error".to_string()),
        after: Some("warning".to_string()),
    };
    let rows: Vec<(&str, Vec<CommitStep>, CommitPick)> = vec![
        ("no steps", vec![], CommitPick::NotCommitted),
        ("lowered by the only step", vec![step(false, Some("warning"), Some("error"))], CommitPick::Made(0)),
        (
            "lowered, then carried",
            vec![step(false, Some("warning"), Some("error")), step(false, Some("warning"), Some("warning"))],
            CommitPick::Made(0),
        ),
        (
            "lowered, raised back, lowered again: the newest",
            vec![
                step(false, Some("warning"), Some("error")),
                step(false, Some("error"), Some("warning")),
                step(false, Some("warning"), Some("error")),
            ],
            CommitPick::Made(2),
        ),
        ("lowered to watch: another loosening", vec![step(false, Some("watch"), Some("error"))], CommitPick::NotCommitted),
        ("lowered in a merge", vec![step(true, Some("warning"), None)], CommitPick::InMerge),
        ("held with no rule file at the parent", vec![step(false, Some("warning"), None)], CommitPick::InMerge),
        (
            "lowered to watch, then raised to warning: held, made by none",
            vec![step(false, Some("watch"), Some("error")), step(false, Some("warning"), Some("watch"))],
            CommitPick::InMerge,
        ),
        ("no rule file at the step", vec![step(false, None, Some("error"))], CommitPick::NotCommitted),
    ];
    for (name, steps, expected) in rows {
        assert_eq!(rule_file_pick(&file("error"), &lowered, &steps), expected, "{name}");
    }
}
