// codechi:test zut
use super::unverified_of;
use crate::{ApprovalCheck, Unverified};
use rules::{Date, Exception, RelPath, RuleFile};
use std::path::PathBuf;

#[test]
fn preserves_rule_file_order_and_verdict_fields() {
    let mut first = Exception::new("first", "a.rs", "reason one", "alice");
    first.what = Some("needle".into());
    first.expires = Some(Date::new(2026, 12, 31).unwrap());
    let second = Exception::new("second", "b.rs", "reason two", "bob");
    let mut rules = RuleFile::new(PathBuf::from("."));
    rules.exceptions = vec![first.clone(), second.clone()];
    let check = ApprovalCheck {
        unverified: vec![
            (second, "second why".into()),
            (Exception::new("other", "c.rs", "other", "other"), "ignored".into()),
            (first, "first why".into()),
        ],
        ..ApprovalCheck::default()
    };
    assert_eq!(unverified_of(&rules, &check), vec![
        Unverified {
            rule: "first".into(),
            path: RelPath::new("a.rs"),
            what: Some("needle".into()),
            expires: "2026-12-31".into(),
            reason: "reason one".into(),
            approved: "alice".into(),
            why: "first why".into(),
        },
        Unverified {
            rule: "second".into(),
            path: RelPath::new("b.rs"),
            what: None,
            expires: "".into(),
            reason: "reason two".into(),
            approved: "bob".into(),
            why: "second why".into(),
        },
    ]);
}
