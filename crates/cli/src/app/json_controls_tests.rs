// codechi:test zut
use super::json_controls::json_controls;

#[test]
fn control_escape_json_rows() {
    for (name, input, expected) in [
        ("tilde", "\"~\"", "\"~\""),
        ("del", "\"\u{7f}\"", "\"\\u007f\""),
        ("c1 first", "\"\u{80}\"", "\"\\u0080\""),
        ("c1 last", "\"\u{9f}\"", "\"\\u009f\""),
        ("nonbreaking space", "\"\u{a0}\"", "\"\u{a0}\""),
        ("already escaped", r#""\u001b""#, r#""\u001b""#),
        ("mixed", "\"x\u{7f}y\u{9b}z\"", "\"x\\u007fy\\u009bz\""),
    ] {
        assert_eq!(json_controls(input), expected, "{name}");
    }
    for (name, input) in [
        ("escape", "\u{1b}"), ("carriage return", "\r"), ("bell", "\u{7}"), ("nul", "\0"),
        ("del", "\u{7f}"), ("c1 first", "\u{80}"), ("csi", "\u{9b}"), ("c1 last", "\u{9f}"),
    ] {
        let json = serde_json::to_string(input).unwrap();
        let output = json_controls(&json);
        assert!(!output.chars().any(|c| matches!(c, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}')), "{name}");
        assert_eq!(serde_json::from_str::<String>(&output).unwrap(), input, "{name}");
    }
}
