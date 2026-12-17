// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn rule_with_check() {
    let mut file = RuleFile::new(".".into());
    file.rules = vec![
        Rule::new("a", Engine::Ruff, "x"),
        Rule::new("b", Engine::Ruff, "y"),
        Rule::new("c", Engine::Ruff, "x"),
    ];
    for (label, engine, check, expected) in [
        ("match", Engine::Ruff, "y", Some("b")),
        ("other engine", Engine::Clippy, "y", None),
        ("first match", Engine::Ruff, "x", Some("a")),
    ] {
        assert_eq!(file.rule_with_check(engine, check).map(|r| r.id.as_str()), expected, "{label}");
    }
}
