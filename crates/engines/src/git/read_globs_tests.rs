// codechi:test rit
//! Unit tests for read_globs.rs: a list of globs is kept as written and compiled as a rule's paths are; missing, not a
//! non-empty list of strings, and a glob that does not compile are `Bad` with the contract's texts.

use super::read_globs;
use crate::ParamError;
use rules::RelPath;
use serde_json::{json, Map, Value};

fn params(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { panic!("not an object") };
    map
}

#[test]
fn a_glob_list_is_read_compiled_or_bad() {
    let globs = "must be a list of glob strings";
    let rows: [(&str, Value, Result<(&[&str], &str, &str), (&str, &str)>); 9] = [
        ("one glob", json!({"g": ["src/*.rs"]}), Ok((&["src/*.rs"], "src/a.rs", "docs/a.rs"))),
        ("two globs", json!({"g": ["docs/A.md", "x/**"]}), Ok((&["docs/A.md", "x/**"], "x/y/z.txt", "docs/B.md"))),
        ("literal outside glob syntax", json!({"g": ["docs/A.md"]}), Ok((&["docs/A.md"], "docs/A.md", "docs/a.md"))),
        ("other keys ignored", json!({"g": ["a/**"], "h": 1}), Ok((&["a/**"], "a/b", "b/a"))),
        ("missing", json!({"h": ["a/**"]}), Err(("g", "a git rule needs it"))),
        ("empty list", json!({"g": []}), Err(("g", globs))),
        ("not a list", json!({"g": "a/**"}), Err(("g", globs))),
        ("a non-string item", json!({"g": ["a/**", 3]}), Err(("g", globs))),
        ("a table", json!({"g": {"a": "b"}}), Err(("g", globs))),
    ];
    for (case, given, want) in rows {
        match (read_globs(&params(given), "g"), want) {
            (Ok((written, scope)), Ok((globs, matched, unmatched))) => {
                assert_eq!(written, globs, "{case}");
                assert!(scope.matches(&RelPath::new(matched)), "{case}: {matched}");
                assert!(!scope.matches(&RelPath::new(unmatched)), "{case}: {unmatched}");
            }
            (Err(got), Err((name, why))) => {
                assert_eq!(got, ParamError::Bad { name: name.to_string(), why: why.to_string() }, "{case}")
            }
            (got, _) => panic!("{case}: {got:?}"),
        }
    }
}

#[test]
fn a_glob_that_does_not_compile_is_bad_with_its_text() {
    let Err(ParamError::Bad { name, why }) = read_globs(&params(json!({"g": ["ok/**", "a["]})), "g") else {
        panic!("a[ was read")
    };
    assert_eq!(name, "g");
    assert!(why.starts_with("bad glob: bad glob \"a[\""), "{why}");
}
