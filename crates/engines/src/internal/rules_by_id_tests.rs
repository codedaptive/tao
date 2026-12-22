// codechi:test rit
//! Unit tests for rules_by_id.rs: the named rules kept in rule-file order, the other fields kept, unknown ids listed once.

use crate::rules_by_id::rules_by_id;
use rules::{Engine, Rule, RuleFile};
use std::path::PathBuf;

fn file() -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("/repo"));
    file.owner = Some("repo".to_string());
    file.rules = vec![Rule::new("a", Engine::Ruff, "E711"), Rule::new("b", Engine::Clippy, "x"), Rule::new("c", Engine::Ruff, "F401")];
    file
}

#[test]
fn the_named_rules_are_kept_and_unknown_ids_listed() {
    let cases: [(&str, &[&str], &[&str], &[&str]); 4] = [
        ("a subset in file order", &["c", "a"], &["a", "c"], &[]),
        ("unknown ids listed in order", &["z", "b", "y"], &["b"], &["z", "y"]),
        ("a duplicate unknown id once", &["z", "z", "a"], &["a"], &["z"]),
        ("no ids, no rules", &[], &[], &[]),
    ];
    for (name, ids, want_rules, want_unknown) in cases {
        let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
        let (kept, unknown) = rules_by_id(&file(), &ids);
        let kept_ids: Vec<&str> = kept.rules.iter().map(|rule| rule.id.as_str()).collect();
        assert_eq!(kept_ids, want_rules, "{name}");
        assert_eq!(unknown, want_unknown, "{name}");
        assert_eq!(kept.owner, Some("repo".to_string()), "{name}");
        assert_eq!(kept.folder, PathBuf::from("/repo"), "{name}");
    }
}
