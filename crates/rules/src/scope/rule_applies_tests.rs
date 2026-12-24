// codechi:test zut

use crate::{Engine, RelPath, Rule, Scope};

#[test]
fn applies_answers_as_its_scope_does() {
    let mut rule = Rule::new("no-unwrap", Engine::Clippy, "clippy::unwrap_used");
    rule.paths = vec!["**/*.rs".to_string()];
    rule.exclude = vec![];
    rule.scope = Scope::build(&["src/**".to_string()], &["src/gen/**".to_string()], None).unwrap();

    for (file, expected) in [
        ("src/lib.rs", true),
        ("src/notes.txt", true),
        ("tests/a.rs", false),
        ("src/gen/out.rs", false),
    ] {
        assert_eq!(rule.applies(&RelPath::new(file)), expected, "{file}");
    }
}
