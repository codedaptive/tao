// codechi:test zut
use super::is_change;
use rules::{Engine, Finding, Kind, RelPath, Severity};

#[test]
fn is_change_marks_git_findings_and_change_rule_ids() {
    for (name, engine, rule, change_rules, expected) in [
        ("git engine", Engine::Git, "any", &[][..], true),
        ("listed rule", Engine::AstGrep, "count", &["count"][..], true),
        ("unlisted rule", Engine::AstGrep, "other", &["count"][..], false),
        ("empty change rules", Engine::Clippy, "other", &[][..], false),
    ] {
        let finding = Finding::new(
            rule, (engine, Kind::Quality, Severity::Error), RelPath::new("a.rs"), 1, None, "violation", "fix",
        );
        assert_eq!(is_change(&finding, change_rules), expected, "{name}");
    }
}
