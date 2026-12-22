// codechi:test rit
//! Unit tests for watch_ids.rs.

use super::watch_ids;
use rules::{Engine, Rule, RuleFile, Severity};
use std::path::PathBuf;

#[test]
fn watch_ids_include_set_aside_rules_in_rule_file_order() {
    let rule = |id, severity, position| Rule {
        severity,
        position,
        ..Rule::new(id, Engine::Ruff, "lint")
    };
    let mut mixed = RuleFile::new(PathBuf::from("."));
    mixed.rules = vec![rule("ordinary", Severity::Error, 0), rule("watch", Severity::Watch, 2)];
    mixed.not_applicable_rules = vec![rule("set-aside-watch", Severity::Watch, 1)];
    let mut no_watch = RuleFile::new(PathBuf::from("."));
    no_watch.rules = vec![rule("ordinary", Severity::Error, 0)];

    for (file, expected) in [(mixed, vec!["set-aside-watch", "watch"]), (no_watch, vec![])] {
        assert_eq!(watch_ids(&file), expected);
    }
}
