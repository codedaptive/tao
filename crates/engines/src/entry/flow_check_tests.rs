// codechi:test zit
//! Unit test for flow_check.rs: a `Flow` entry's check is given the rule's check name and its params, and its error
//! comes back as it is; params that are not a table are `Bad`; an `Args` entry is `Ok` whatever the params.

use super::entry_cmd_tests::fake_entry;
use super::{flow_check, Params, Pick};
use crate::ParamError;
use serde_json::{json, Map, Value};

fn bad(name: &str, why: &str) -> Result<(), ParamError> {
    Err(ParamError::Bad { name: name.to_string(), why: why.to_string() })
}

/// Refuses `limit` above 3, but only for the check `strict`: an answer that differs by check proves the name arrives.
fn strict_limit(check: &str, params: &Map<String, Value>) -> Result<(), ParamError> {
    match params.get("limit").and_then(Value::as_u64) {
        Some(limit) if check == "strict" && limit > 3 => {
            Err(ParamError::Bad { name: "limit".to_string(), why: "strict allows at most 3".to_string() })
        }
        _ => Ok(()),
    }
}

#[test]
fn the_flows_check_decides_with_the_check_name_and_the_params() {
    let flow = fake_entry(Pick::None, Params::Flow { check: strict_limit }, None);
    let args = fake_entry(Pick::None, Params::Args(&[]), None);
    let rows: [(&str, &str, Value, Result<(), ParamError>); 7] = [
        ("strict over the limit", "strict", json!({"limit": 5}), bad("limit", "strict allows at most 3")),
        ("strict at the limit", "strict", json!({"limit": 3}), Ok(())),
        ("another check over the limit", "loose", json!({"limit": 5}), Ok(())),
        ("empty table", "strict", json!({}), Ok(())),
        ("not a table", "strict", json!(["limit"]), bad("params", "not a table of named params")),
        ("args entry, any keys", "strict", json!({"limit": 5, "foo": 1}), Ok(())),
        ("args entry, not a table", "strict", json!(["limit"]), Ok(())),
    ];
    for (case, check, params, want) in rows {
        let entry = if case.starts_with("args entry") { &args } else { &flow };
        assert_eq!(flow_check(entry, check, &params), want, "{case}");
    }
}
