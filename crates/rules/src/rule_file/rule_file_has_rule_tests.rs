// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn has_rule() {
    let mut file = RuleFile::new(".".into());
    file.rules.push(Rule::new("a", Engine::Ruff, "x"));
    file.not_applicable_rules.push(Rule::new("b", Engine::Ruff, "y"));
    for (label, id, expected) in [
        ("applicable", "a", true),
        ("aside only", "b", true),
        ("neither", "c", false),
    ] {
        assert_eq!(file.has_rule(id), expected, "{label}");
    }
}
