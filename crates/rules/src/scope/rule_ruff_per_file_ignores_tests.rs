// codechi:test zut
use crate::{Engine, Rule};
use std::collections::BTreeMap;

#[test]
fn ruff_per_file_ignores_returns_globs_with_string_items() {
    let rows = [
        ("empty selectors", r#"per_file_ignores = { "tests/**" = [] }"#, vec![("tests/**", vec![])]),
        ("absent", "", vec![]),
        ("not a table", "per_file_ignores = 3", vec![]),
        ("valid", "per_file_ignores = { \"tests/**\" = [\"S101\", \"E501\"], \"src/**\" = [\"F\"] }", vec![("tests/**", vec!["S101", "E501"]), ("src/**", vec!["F"])]),
        ("mixed", "per_file_ignores = { \"a\" = [1, \"E\"], \"b\" = \"F\" }", vec![("a", vec!["E"])]),
    ];
    for (name, text, expected) in rows {
        let mut rule = Rule::new("r", Engine::Ruff, "E");
        rule.params = toml::from_str(text).unwrap();
        let expected: BTreeMap<String, Vec<String>> = expected.into_iter()
            .map(|(glob, items)| (glob.to_string(), items.into_iter().map(str::to_string).collect()))
            .collect();
        assert_eq!(rule.ruff_per_file_ignores(), expected, "{name}");
    }
}
