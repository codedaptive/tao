// codechi:test zut
use crate::test_json::to_json;
use crate::Uncertain;
use rules::{Engine, RelPath};

#[test]
fn serializes_uncertain_in_field_order() {
    let entry = Uncertain {
        rule: "lint".into(),
        engine: Engine::AstGrep,
        path: RelPath::new("src/a.rs"),
        why: "no added lines".into(),
    };
    assert_eq!(to_json(&entry), r#"{"rule":"lint","engine":"ast-grep","path":"src/a.rs","why":"no added lines"}"#);
}
