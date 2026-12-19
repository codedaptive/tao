// codechi:test zut
use super::ripgrep_text;
use serde_json::json;

#[test]
fn reads_text_or_standard_base64() {
    for (data, expected) in [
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
        assert_eq!(ripgrep_text(&data).as_deref(), expected, "{data}");
    }
}
