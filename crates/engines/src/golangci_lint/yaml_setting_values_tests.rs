// codechi:test zut

use super::yaml_setting_values;
use super::SettingValue::{self, Bool, List, Number, Other, Text};
use crate::yaml::YamlEntry;
use crate::yaml::YamlValue::{self, Nested, Null, Plain, Quoted};

fn e(path: &[&str], item: bool, value: YamlValue) -> YamlEntry {
    YamlEntry { path: path.iter().map(|key| key.to_string()).collect(), item, line: 1, value }
}

fn p(text: &str) -> YamlValue {
    Plain(text.to_string())
}

fn q(text: &str) -> YamlValue {
    Quoted(text.to_string())
}

fn some(item: &str) -> Option<String> {
    Some(item.to_string())
}

#[test]
fn yaml_setting_values_cases() {
    let rows: Vec<(&str, Vec<YamlEntry>, Vec<(&str, SettingValue)>)> = vec![
        ("no entries", vec![], vec![]),
        ("booleans", vec![e(&["a"], false, p("True")), e(&["b"], false, p("false"))],
            vec![("a", Bool(true)), ("b", Bool(false))]),
        ("numbers", vec![e(&["a"], false, p("0.8")), e(&["b"], false, p("0x10"))],
            vec![("a", Number(0.8)), ("b", Number(16.0))]),
        ("text", vec![e(&["a"], false, p("bool true"))], vec![("a", Text("bool true".to_string()))]),
        ("quoted boolean", vec![e(&["a"], false, q("true"))], vec![("a", Text("true".to_string()))]),
        ("null", vec![e(&["a"], false, Null)], vec![("a", SettingValue::Null)]),
        ("quoted empty text", vec![e(&["a"], false, q(""))], vec![("a", Text(String::new()))]),
        ("list, then a sibling",
            vec![e(&["a"], false, Nested), e(&["a"], true, p("x")), e(&["a"], true, q("200")), e(&["a"], true, Null),
                e(&["b"], false, p("y"))],
            vec![("a", List(vec![some("x"), some("200"), some("")])), ("b", Text("y".to_string()))]),
        ("nothing under it, then a sibling", vec![e(&["a"], false, Nested), e(&["b"], false, p("true"))],
            vec![("a", List(vec![])), ("b", Bool(true))]),
        ("mapping", vec![e(&["a"], false, Nested), e(&["a", "b"], false, p("true"))],
            vec![("a", Other), ("a.b", Bool(true))]),
        ("mapping item in a list",
            vec![e(&["a"], false, Nested), e(&["a"], true, p("x")), e(&["a"], true, Nested),
                e(&["a", "b"], false, p("true"))],
            vec![("a", List(vec![some("x"), None])), ("a.b", Bool(true))]),
        ("one key in two items",
            vec![e(&["a"], false, Nested), e(&["a"], true, Nested), e(&["a", "b"], false, Nested),
                e(&["a", "b"], true, p("x")), e(&["a"], true, Nested), e(&["a", "b"], false, Nested),
                e(&["a", "b"], true, p("y"))],
            vec![("a", List(vec![None, None])), ("a.b", List(vec![some("x")])),
                ("a.b", List(vec![some("y")]))]),
    ];
    let failed: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, entries, want)| {
            let got = yaml_setting_values(&entries);
            let want: Vec<(Vec<String>, SettingValue)> =
                want.into_iter().map(|(path, value)| (path.split('.').map(String::from).collect(), value)).collect();
            (got != want).then(|| format!("{case}: got {got:?}, wanted {want:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
