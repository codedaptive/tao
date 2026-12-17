// codechi:test zit
use super::git_params;
use crate::ParamError;
use serde_json::{json, Map, Value};

fn params(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else { panic!("not an object") };
    map
}

fn bad(name: &str, why: &str) -> Result<(), ParamError> {
    Err(ParamError::Bad { name: name.to_string(), why: why.to_string() })
}

#[test]
fn each_check_reads_only_its_own_params() {
    let ratio_only = "a git test_ratio rule reads only the `max_ratio`, `floor`, `test_paths` param";
    let co_only = "a git co_change rule reads only the `changed`, `with` param";
    let ca_only = "a git change_adds rule reads only the `changed`, `adds` param";
    let needs = "a git rule needs it";
    let globs = "must be a list of glob strings";
    let ratio = json!({"max_ratio": 1.5, "floor": 40, "test_paths": ["tests/**"]});
    let co = json!({"changed": ["src/*.rs"], "with": ["docs/A.md"]});
    let rows: [(&str, Value, Result<(), ParamError>); 21] = [
        ("test_ratio", ratio.clone(), Ok(())),
        ("co_change", co.clone(), Ok(())),
        ("test_ratio", json!({"max_ratio": 1.5, "floor": 40, "test_paths": ["t/**"], "foo": 1}), bad("foo", ratio_only)),
        ("test_ratio", json!({"max_ratio": 0, "floor": 40, "test_paths": ["t/**"]}), bad("max_ratio", "must be a number from 0.1 to 100")),
        ("test_ratio", co.clone(), bad("changed", ratio_only)),
        ("co_change", json!({"changed": ["a/**"], "with": ["d.md"], "foo": 1}), bad("foo", co_only)),
        ("co_change", ratio.clone(), bad("floor", co_only)),
        ("co_change", json!({"with": ["d.md"]}), bad("changed", needs)),
        ("co_change", json!({"changed": ["a/**"]}), bad("with", needs)),
        ("co_change", json!({"changed": [], "with": ["d.md"]}), bad("changed", globs)),
        ("co_change", json!({"changed": ["a/**"], "with": [7]}), bad("with", globs)),
        ("change_adds", json!({"changed": ["docs/**"], "adds": ["^version: "]}), Ok(())),
        ("change_adds", json!({"changed": ["docs/**"], "adds": ["^version: "], "foo": 1}), bad("foo", ca_only)),
        ("change_adds", co, bad("with", ca_only)),
        ("change_adds", json!({"changed": ["docs/**"]}), bad("adds", needs)),
        ("line_refs", json!({"extensions": ["rs"]}), Ok(())),
        ("line_refs", json!({"foo": 1}), bad("foo", "a git line_refs rule reads only the `extensions` param")),
        ("line_refs", json!({}), bad("extensions", needs)),
        ("line_refs", json!({"extensions": [""]}), bad("extensions", "an extension is empty")),
        ("other", json!({"anything": 1}), Ok(())),
        ("other", json!({}), Ok(())),
    ];
    for (check, given, want) in rows {
        assert_eq!(git_params(check, &params(given.clone())), want, "{check} {given}");
    }
}

#[test]
fn a_bad_glob_is_bad_with_its_text() {
    let given = params(json!({"changed": ["a["], "with": ["d.md"]}));
    let Err(ParamError::Bad { name, why }) = git_params("co_change", &given) else { panic!("a[ was read") };
    assert_eq!(name, "changed");
    assert!(why.starts_with("bad glob: bad glob \"a[\""), "{why}");
}
