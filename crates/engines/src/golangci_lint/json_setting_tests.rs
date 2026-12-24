// codechi:test zut

use super::json_setting;
use super::SettingValue::{Bool, List, Null, Number, Other, Text};
use serde_json::json;

#[test]
fn json_setting_cases() {
    let some = |item: &str| Some(item.to_string());
    let rows = [
        ("boolean", json!(true), Bool(true)),
        ("whole number", json!(3), Number(3.0)),
        ("fraction", json!(0.8), Number(0.8)),
        ("text", json!("true"), Text("true".to_string())),
        ("null", json!(null), Null),
        ("empty text", json!(""), Text(String::new())),
        ("empty list", json!([]), List(vec![])),
        ("scalar items", json!(["a", 200, false, null]), List(vec![some("a"), some("200"), some("false"), some("")])),
        ("nested items", json!(["a", ["b"], {"c": 1}]), List(vec![some("a"), None, None])),
        ("empty mapping, as YAML reads it", json!({}), List(vec![])),
        ("mapping", json!({"a": true}), Other),
    ];
    let failed: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, value, want)| {
            let got = json_setting(&value);
            (got != want).then(|| format!("{case}: got {got:?}, wanted {want:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
