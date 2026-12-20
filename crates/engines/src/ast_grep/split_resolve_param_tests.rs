// codechi:test zut
use super::split_resolve_param;
use serde_json::json;

#[test]
fn resolve_is_the_only_param() {
    let bad_keys = std::collections::BTreeMap::from([((1, 2), "value")]);
    assert_eq!(split_resolve_param(&bad_keys, "x"), Ok(None));
    for (params, want) in [
        (json!([]), Ok(None)),
        (json!({"x":2}), Ok(None)),
        (json!({"resolve":"cfg"}), Ok(Some("cfg".into()))),
        (json!({"resolve":3,"count":1}), Err("param resolve in x: not a string naming Ting's config".into())),
        (json!({"resolve":"cfg","count":1,"z":true}), Err("param count in x: resolve takes no other param".into())),
        (json!({"resolve":"cfg","x":1}), Err("param x in x: resolve takes no other param".into())),
    ] {
        assert_eq!(split_resolve_param(&params, "x"), want, "{params}");
    }
}
