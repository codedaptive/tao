// codechi:test zut
use super::ripgrep_params;
use crate::ParamError;
use serde_json::json;

#[test]
fn takes_only_an_optional_boolean_ignore_case() {
    for (params, bad) in [
        (json!({}), None),
        (json!({"ignore_case": true}), None),
        (json!({"ignore_case": false}), None),
        (json!({"ignore_case": "true"}), Some("ignore_case")),
        (json!({"ignore_case": 1}), Some("ignore_case")),
        (json!({"ignore_case": true, "glob": "*.rs"}), Some("glob")),
    ] {
        let result = ripgrep_params("x", params.as_object().unwrap());
        match bad {
            None => assert_eq!(result, Ok(()), "{params}"),
            Some(key) => assert!(matches!(result, Err(ParamError::Bad { name, .. }) if name == key), "{params}"),
        }
    }
}
