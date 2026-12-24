// codechi:test zut
use super::write_check_json::write_check_json;
use serde_json::json;

#[test]
fn non_object_keeps_its_shape() {
    for (case, input, expected) in [
        ("null", json!(null), "null\n"),
        ("array", json!([42]), "[42]\n"),
        ("number", json!(42), "42\n"),
        ("string", json!("ok"), "\"ok\"\n"),
        ("boolean", json!(true), "true\n"),
        ("del and csi", json!("\u{7f}\u{9b}"), "\"\\u007f\\u009b\"\n"),
    ] {
        let mut out = Vec::new();
        let saved = write_check_json(input.clone(), &[], &mut out).unwrap();
        assert_eq!(out, expected.as_bytes(), "{case}");
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&out).unwrap(), input, "{case}");
        assert_eq!((saved.output_tokens, saved.engine_runs), (1, 0), "{case}");
    }
    let mut out = super::failing_out::FailingOut::after(5);
    assert!(write_check_json(json!([123456]), &[], &mut out).is_err());
    assert_eq!(out.written, b"[1234");
}

#[test]
fn object_strings_escape_control_characters() {
    for (case, raw, escaped) in [
        ("esc in object value", "\u{1b}", r"\u001b"),
        ("nul in object value", "\0", r"\u0000"),
        ("cr in object value", "\r", r"\r"),
        ("del in object value", "\u{7f}", r"\u007f"),
        ("csi in object value", "\u{9b}", r"\u009b"),
    ] {
        let input = format!("before{raw}after");
        let mut out = Vec::new();
        write_check_json(json!({"text": input}), &[], &mut out).unwrap();
        let text = std::str::from_utf8(&out).unwrap();
        assert!(text.contains(escaped), "{case}: missing escape");
        assert!(!text.contains(raw), "{case}: raw control character");
        let parsed: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(parsed["text"], input, "{case}: round trip");
    }
}
