// codechi:test zut
use super::RuleFile;
use crate::{Engine, Rule, Severity};

#[test]
fn is_watch() {
    let mut file = RuleFile::new(".".into());
    for (id, severity) in [("w", Severity::Watch), ("e", Severity::Error), ("a", Severity::Warning)] {
        file.rules.push(Rule { severity, ..Rule::new(id, Engine::Ruff, "x") });
    }
    for (label, id, expected) in [
        ("watch", "w", true),
        ("error", "e", false),
        ("warning", "a", false),
        ("unknown", "u", false),
    ] {
        assert_eq!(file.is_watch(id), expected, "{label}");
    }
}
