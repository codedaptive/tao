// codechi:test zut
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
        ("git", Engine::Git, Some("setup-vs-tests"), vec![]),
    ] {
        let mut rule = Rule::new(name, engine, "lint");
        if let Some(count) = count {
            rule.params.insert("count".into(), count.into());
        }
        let mut rules = RuleFile::new(PathBuf::from("."));
        rules.rules.push(rule);
        assert_eq!(change_rule_ids(&rules), expected, "{name}");
    }
    let mut rules = RuleFile::new(PathBuf::from("."));
    assert!(change_rule_ids(&rules).is_empty(), "empty");
    let mut numeric = Rule::new("numeric", Engine::AstGrep, "lint");
    numeric.params.insert("count".into(), 1_i64.into());
    let change = |id: &str, position| {
        let mut rule = Rule::new(id, Engine::AstGrep, "lint");
        rule.position = position;
        rule.params.insert("count".into(), "setup-vs-tests".into());
        rule
    };
    rules.rules = vec![change("last", 2), numeric, change("active", 1)];
    rules.not_applicable_rules = vec![change("aside", 1), change("first", 0)];
    assert_eq!(change_rule_ids(&rules), ["first", "active", "aside", "last"], "merged order");
}
