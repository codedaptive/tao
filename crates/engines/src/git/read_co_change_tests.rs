// codechi:test rit
//! Unit tests for read_co_change.rs: `changed` and `with` read and compiled, `with` kept as written; each missing or
//! wrong param, in that order, and a bad glob are `Bad`.

use super::read_co_change;
use crate::ParamError;
use rules::RelPath;
use serde_json::{json, Map, Value};

fn params(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { panic!("not an object") };
    map
}

fn bad(name: &str, why: &str) -> ParamError {
    ParamError::Bad { name: name.to_string(), why: why.to_string() }
}

#[test]
fn good_params_are_read() {
    let given = params(json!({"changed": ["crates/*/src/lib.rs"], "with": ["docs/INTERFACE.md"], "other": 1}));
    let co = read_co_change(&given).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(co.with_globs, ["docs/INTERFACE.md"]);
    let rows = [
        ("changed", "crates/rules/src/lib.rs", true),
        ("changed", "crates/rules/src/main.rs", false),
        ("changed", "docs/INTERFACE.md", false),
        ("with", "docs/INTERFACE.md", true),
        ("with", "docs/SPEC.md", false),
        ("with", "crates/rules/src/lib.rs", false),
    ];
    for (which, path, want) in rows {
        let scope = if which == "changed" { &co.changed } else { &co.with };
        assert_eq!(scope.matches(&RelPath::new(path)), want, "{which} {path}");
    }
}

#[test]
fn a_missing_or_wrong_param_is_bad() {
    let needs = "a git rule needs it";
    let globs = "must be a list of glob strings";
    let rows = [
        (json!({"with": ["d.md"]}), bad("changed", needs)),
        (json!({"changed": ["a/**"]}), bad("with", needs)),
        (json!({}), bad("changed", needs)),
        (json!({"changed": [], "with": ["d.md"]}), bad("changed", globs)),
        (json!({"changed": ["a/**"], "with": []}), bad("with", globs)),
        (json!({"changed": ["a/**"], "with": [1]}), bad("with", globs)),
        (json!({"changed": "a/**", "with": ["d.md"]}), bad("changed", globs)),
    ];
    for (given, want) in rows {
        assert_eq!(read_co_change(&params(given.clone())).err(), Some(want), "{given}");
    }
}

#[test]
fn a_bad_glob_is_bad_with_its_text() {
    let Err(ParamError::Bad { name, why }) = read_co_change(&params(json!({"changed": ["a/**"], "with": ["a["]})))
    else {
        panic!("a[ was read")
    };
    assert_eq!(name, "with");
    assert!(why.starts_with("bad glob: bad glob \"a[\""), "{why}");
}
