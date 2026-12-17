// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn rule() {
    let mut file = RuleFile::new(".".into());
    file.rules = vec![
        Rule::new("a", Engine::Ruff, "first"),
        Rule::new("b", Engine::Ruff, "unique"),
        Rule::new("a", Engine::Ruff, "last"),
    ];
    file.not_applicable_rules.push(Rule::new("c", Engine::Ruff, "aside"));
    for (label, id, expected) in [
        ("found", "b", Some("unique")),
        ("missing", "d", None),
        ("aside only", "c", None),
        ("duplicate", "a", Some("first")),
    ] {
        assert_eq!(file.rule(id).map(|r| r.check.as_str()), expected, "{label}");
    }
}
