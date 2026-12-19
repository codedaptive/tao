// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn is_set_aside() {
    let mut file = RuleFile::new(".".into());
    file.rules.push(Rule::new("a", Engine::Ruff, "x"));
    file.not_applicable_rules.push(Rule::new("b", Engine::Ruff, "y"));
    let cloned = file.not_applicable_rules[0].clone();
    for (label, rule, expected) in [
        ("set aside", &file.not_applicable_rules[0], true),
        ("applicable", &file.rules[0], false),
        ("clone", &cloned, false),
    ] {
        assert_eq!(file.is_set_aside(rule), expected, "{label}");
    }
}
