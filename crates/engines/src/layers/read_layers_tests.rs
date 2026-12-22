// codechi:test zit
//! Unit tests for read_layers.rs.

use super::{read_layers, LayersSpec};
use crate::ParamError;
use serde_json::{json, Map, Value};

fn params(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { panic!("not an object") };
    map
}

#[test]
fn good_params_are_read() {
    let cases = [
        (
            json!({"layers": ["packages/libs/", "packages/kits", "apps"], "place": {"packages/libs/x/": "packages/kits/"}}),
            LayersSpec {
                layers: vec!["packages/libs".into(), "packages/kits".into(), "apps".into()],
                place: vec![("packages/libs/x".into(), 1)],
            },
        ),
        (json!({"layers": ["a", "a/b"]}), LayersSpec { layers: vec!["a".into(), "a/b".into()], place: vec![] }),
        (json!({"layers": ["a"], "place": {}}), LayersSpec { layers: vec!["a".into()], place: vec![] }),
        (json!({"layers": ["./a", "a/./b"]}), LayersSpec { layers: vec!["a".into(), "a/b".into()], place: vec![] }),
        (
            json!({"layers": ["a", "b"], "place": {"./x/": "./b/"}}),
            LayersSpec { layers: vec!["a".into(), "b".into()], place: vec![("x".into(), 1)] },
        ),
    ];
    for (given, want) in cases {
        assert_eq!(read_layers(&params(given.clone())), Ok(want), "{given}");
    }
}

/// Each row: the params, the param the refusal names, and a text its why must hold (the item, or "given twice").
#[test]
fn each_refusal_names_the_param_and_the_item() {
    let twice = "given twice";
    let cases = [
        (json!({"layers": ["a"], "other": 1}), "other", "other"),
        (json!({"other": 1}), "other", "other"),
        (json!({}), "layers", ""),
        (json!({"place": {"a": "a"}}), "layers", ""),
        (json!({"layers": []}), "layers", ""),
        (json!({"layers": "a"}), "layers", ""),
        (json!({"layers": ["a", 1]}), "layers", ""),
        (json!({"layers": [""]}), "layers", "``"),
        (json!({"layers": ["/"]}), "layers", "`/`"),
        (json!({"layers": ["/abs"]}), "layers", "/abs"),
        (json!({"layers": ["\\abs"]}), "layers", "\\abs"),
        (json!({"layers": ["a*"]}), "layers", "a*"),
        (json!({"layers": ["a?"]}), "layers", "a?"),
        (json!({"layers": ["a[b]"]}), "layers", "a[b]"),
        (json!({"layers": ["{a,b}"]}), "layers", "{a,b}"),
        (json!({"layers": ["a//b"]}), "layers", "a//b"),
        (json!({"layers": ["../a"]}), "layers", "../a"),
        (json!({"layers": ["a/../b"]}), "layers", "a/../b"),
        (json!({"layers": ["."]}), "layers", "`.`"),
        (json!({"layers": ["./"]}), "layers", "`./`"),
        (json!({"layers": ["libs/", "libs"]}), "layers", twice),
        (json!({"layers": ["libs", "./libs"]}), "layers", twice),
        (json!({"layers": ["a", "b", "a"], "place": "x"}), "layers", twice),
        (json!({"layers": ["a"], "place": "x"}), "place", ""),
        (json!({"layers": ["a"], "place": {"x": 1}}), "place", ""),
        (json!({"layers": ["a"], "place": {"../x": "a"}}), "place", "../x"),
        (json!({"layers": ["a"], "place": {"x*": "a"}}), "place", "x*"),
        (json!({"layers": ["a"], "place": {"x": "a", "x/": "a"}}), "place", twice),
        (json!({"layers": ["a", "b"], "place": {"a": "b"}}), "place", twice),
        (json!({"layers": ["a", "b"], "place": {"a/": "b"}}), "place", twice),
        (json!({"layers": ["a", "b"], "place": {"./a": "b"}}), "place", twice),
        (json!({"layers": ["a"], "place": {".": "a"}}), "place", "`.`"),
        (json!({"layers": ["a", "b"], "place": {"x": "c"}}), "place", "`c`"),
        (json!({"layers": ["a", "b"], "place": {"x": "b/c"}}), "place", "b/c"),
    ];
    for (given, name, holds) in cases {
        match read_layers(&params(given.clone())) {
            Err(ParamError::Bad { name: said, why }) => {
                assert_eq!(said, name, "{given}: {why}");
                assert!(why.contains(holds), "{given}: {why}");
            }
            other => panic!("{given}: {other:?}"),
        }
    }
}
