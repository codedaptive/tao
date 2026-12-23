// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule};

#[test]
fn all_rules_of_engine() {
    let mut file = RuleFile::new(".".into());
    let ruff = |id: &str| Rule::new(id, Engine::Ruff, "E1");
    file.rules = vec![ruff("z"), Rule::new("b", Engine::Clippy, "x"), ruff("a")];
    file.not_applicable_rules = vec![ruff("y"), Rule::new("c", Engine::ShellCheck, "s"), ruff("d")];
    for (label, engine, expected) in [
        ("both in order", Engine::Ruff, vec!["z", "a", "y", "d"]),
        ("aside only", Engine::ShellCheck, vec!["c"]),
        ("absent", Engine::SwiftLint, vec![]),
    ] {
        let rules = file.all_rules_of_engine(engine);
        assert_eq!(rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), expected, "{label}");
    }
}
