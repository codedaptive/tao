// codechi:test zut
use super::write_check_json::write_check_json;
use serde_json::json;

#[test]
fn non_object_keeps_its_shape() {
    for (case, input, expected) in [("null", json!(null), "null\n"), ("array", json!([42]), "[42]\n")] {
        let mut out = Vec::new();
        let saved = write_check_json(input, &[], &mut out);
        assert_eq!(out, expected.as_bytes(), "{case}");
        assert_eq!((saved.output_tokens, saved.engine_runs), (1, 0), "{case}");
    }
}
