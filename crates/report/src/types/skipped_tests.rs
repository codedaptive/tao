// codechi:test zut
use crate::test_json::to_json;
use crate::Skipped;
use rules::{Engine, RelPath};

#[test]
fn serializes_rule_engine_path_and_reason_in_order() {
    let entry = Skipped {
        rule: "lint".into(),
        engine: Engine::AstGrep,
        path: RelPath::new("src/a.rs"),
        why: "unreadable".into(),
    };
    assert_eq!(to_json(&entry), r#"{"rule":"lint","engine":"ast-grep","path":"src/a.rs","why":"unreadable"}"#);
}
