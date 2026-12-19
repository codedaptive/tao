// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn has_engine() {
    let mut file = RuleFile::new(".".into());
    file.rules.push(Rule::new("a", Engine::Ruff, "x"));
    file.not_applicable_rules.push(Rule::new("b", Engine::Clippy, "y"));
    for (label, engine, expected) in [
        ("present", Engine::Ruff, true),
        ("absent", Engine::SwiftLint, false),
        ("aside only", Engine::Clippy, false),
    ] {
        assert_eq!(file.has_engine(engine), expected, "{label}");
    }
}
