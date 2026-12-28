// codechi:test zut
use super::{rule_extensions_at, RuleExtensions};
use ports_fakes::FakeFiles;
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn rule_extensions_at_cases() {
    let embedded = Rule {
        embedded_text: Some("id: no-unwrap\nlanguage: rust\nrule:\n  pattern: $X.unwrap()\n"),
        ..Rule::new("tm-no-unwrap", Engine::AstGrep, "no-unwrap.yml")
    };
    let unreadable = Rule::new("own", Engine::AstGrep, "own.yml");
    for (rule, folder, expected) in [
        (embedded, None, RuleExtensions(Some(vec!["rs"]))),
        (unreadable, Some(Path::new("/w")), RuleExtensions(None)),
    ] {
        assert_eq!(rule_extensions_at(&rule, folder, &FakeFiles::new(), &[]), expected, "{}", rule.id);
    }
}
