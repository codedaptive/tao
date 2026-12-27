// codechi:test zut
use crate::test_json::to_json;
use crate::OverrideInForce;

#[test]
fn override_in_force_serializes_in_field_order() {
    let entry = OverrideInForce { setting: "lint.ignore".into(), file: "pyproject.toml".into() };
    assert_eq!(to_json(&entry), r#"{"setting":"lint.ignore","file":"pyproject.toml"}"#);
}
