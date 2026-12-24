// codechi:test zut
use super::ripgrep_text;
use serde_json::json;

#[test]
fn reads_text_or_standard_base64() {
    let mut failures = Vec::new();
    for (data, expected) in [
        (json!({"bytes":"Y==="}), None),
        (json!({"bytes":"A==="}), None),
        (json!({"text":"abc","bytes":"YQ=="}), None),
        (json!({"bytes":1234}), None),
        (json!({"text":"abc"}), Some("abc")),
        (json!({"bytes":"YWJj"}), Some("abc")),
        (json!({"bytes":"w6k="}), Some("é")),
        (json!({"bytes":"/w=="}), Some("�")),
        (json!({"bytes":"Pj4+"}), Some(">>>")),
        (json!({"bytes":"YW=J"}), None),
        (json!({"bytes":"YQ="}), None),
        (json!({"bytes":"YQ?="}), None),
        (json!({"bytes":"YR=="}), None),
        (json!({"text":3}), None),
        (json!({}), None),
    ] {
        let got = ripgrep_text(&data);
        if got.as_deref() != expected {
            failures.push(format!("{data}: got {got:?}, wanted {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
