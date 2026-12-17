// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn rules_of_engine() {
    let mut file = RuleFile::new(".".into());
    file.rules = vec![
        Rule::new("z", Engine::Ruff, "x"),
        Rule::new("b", Engine::Clippy, "y"),
        Rule::new("a", Engine::Ruff, "w"),
    ];
    file.not_applicable_rules = vec![Rule::new("aside", Engine::Ruff, "v"), Rule::new("gone", Engine::ShellCheck, "s")];
    for (label, engine, expected) in [
        ("file order", Engine::Ruff, vec!["z", "a"]),
        ("none", Engine::SwiftLint, vec![]),
        ("aside only", Engine::ShellCheck, vec![]),
    ] {
        let rules = file.rules_of_engine(engine);
        assert_eq!(rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), expected, "{label}");
    }
}
