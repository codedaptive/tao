// codechi:test zut
use super::clippy_answered;

#[test]
fn clippy_answered_counts_records() {
    let pair = concat!(
        "{\"reason\":\"compiler-message\",\"message\":{\"code\":{\"code\":\"a_b\"}}}\n",
        "{\"reason\":\"compiler-message\",\"message\":{\"code\":{\"code\":\"x\"}}}\r\n",
        "{\"reason\":\"build-finished\",\"success\":true}\n",
    );
    let warning = r#"{"reason":"compiler-message","message":{"code":{"code":"é"},"level":"warning"}}"#;
    for (label, stdout, checks, expected) in [
        ("none", pair, &["other"][..], 0),
        ("whole line", pair, &["a-b"], 64),
        ("two checks", pair, &["x", "a-b"], 127),
        ("unreadable", "not JSON", &["x"], 0),
        ("unicode", warning, &["warnings", "é"], 79),
        ("unknown", r#"{"reason":"compiler-message","message":{"code":{"code":"E0602"},"message":"`x`"}}"#, &["x"], 81),
        ("finished", r#"{"reason":"build-finished","success":true}"#, &["warnings"], 0),
    ] {
        assert_eq!(clippy_answered(stdout, checks), expected, "{label}");
    }
}
