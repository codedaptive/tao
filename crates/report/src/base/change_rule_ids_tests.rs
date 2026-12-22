// codechi:test rit
use super::change_rule_ids;
use rules::{Engine, Rule, RuleFile};
use std::path::PathBuf;

#[test]
fn only_ast_grep_setup_vs_tests_count_rules_are_change_rules() {
    for (name, engine, count, expected) in [
        ("matching", Engine::AstGrep, Some("setup-vs-tests"), vec!["matching"]),
        ("other-count", Engine::AstGrep, Some("other"), vec![]),
        ("no-count", Engine::AstGrep, None, vec![]),
        ("other-engine", Engine::Clippy, Some("setup-vs-tests"), vec![]),
    ] {
        let mut rule = Rule::new(name, engine, "lint");
        if let Some(count) = count {
            rule.params.insert("count".into(), count.into());
        }
        let mut rules = RuleFile::new(PathBuf::from("."));
        rules.rules.push(rule);
        assert_eq!(change_rule_ids(&rules), expected, "{name}");
    }
}
