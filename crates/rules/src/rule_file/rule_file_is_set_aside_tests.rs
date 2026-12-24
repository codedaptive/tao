// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn is_set_aside() {
    let mut file = RuleFile::new(".".into());
    file.rules.push(Rule::new("a", Engine::Ruff, "x"));
    file.not_applicable_rules.push(Rule::new("b", Engine::Ruff, "y"));
    let cloned = file.not_applicable_rules[0].clone();
    let mut none = RuleFile::new(".".into());
    none.rules.push(Rule::new("c", Engine::Ruff, "z"));
    for (label, owner, rule, expected) in [
        ("set aside", &file, &file.not_applicable_rules[0], true),
        ("applicable", &file, &file.rules[0], false),
        ("clone", &file, &cloned, false),
        ("none set aside", &none, &none.rules[0], false),
    ] {
        assert_eq!(owner.is_set_aside(rule), expected, "{label}");
    }
}
