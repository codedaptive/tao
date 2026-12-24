// codechi:test zut
use super::read_change_adds;
use crate::ParamError;
use regex::Regex;
use serde_json::json;

#[test]
fn read_change_adds_checks_changed_then_compiles_patterns_in_order() {
    let missing = "a git rule needs it";
    let list = "must be a list of pattern strings";
    let rows = [
        (json!({"changed": ["*.md"], "adds": ["^version:", "#+"]}), Ok(["^version:", "#+"])),
        (json!({"changed": ["["], "adds": ["("]}), Err(("changed", "bad glob: bad glob \"[\""))),
        (json!({"changed": ["*.md"], "adds": "ok"}), Err(("adds", list))),
        (json!({}), Err(("changed", missing))),
        (json!({"changed": ["*.md"]}), Err(("adds", missing))),
        (json!({"changed": ["*.md"], "adds": []}), Err(("adds", list))),
        (json!({"changed": ["*.md"], "adds": ["ok", 3]}), Err(("adds", list))),
        (json!({"changed": ["*.md"], "adds": ["ok", "("]}), Err(("adds", "bad pattern: "))),
    ];
    for (params, expected) in rows {
        match (read_change_adds(params.as_object().unwrap()), expected) {
            (Ok(ca), Ok(patterns)) => {
                assert_eq!(ca.adds.iter().map(Regex::as_str).collect::<Vec<_>>(), patterns, "{params}");
            }
            (Err(ParamError::Bad { name, why }), Err((key, reason))) => {
                assert_eq!(name, key, "{params}");
                if reason.starts_with("bad ") {
                    assert!(why.starts_with(reason), "{params}: {why}");
                } else {
                    assert_eq!(why, reason, "{params}");
                }
            }
            other => panic!("{params}: {other:?}"),
        }
    }
}
