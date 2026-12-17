// codechi:test zit
use crate::{Engine, Rule};

#[test]
fn ruff_ignore_returns_string_items_in_order() {
    let rows = [
        ("absent", "", vec![]),
        ("strings", "ignore = [\"E501\", \"F401\"]", vec!["E501", "F401"]),
        ("mixed", "ignore = [1, \"E\"]", vec!["E"]),
        ("not an array", "ignore = \"E\"", vec![]),
    ];
    for (name, text, expected) in rows {
        let mut rule = Rule::new("r", Engine::Ruff, "E");
        rule.params = toml::from_str(text).unwrap();
        assert_eq!(rule.ruff_ignore(), expected, "{name}");
    }
}
