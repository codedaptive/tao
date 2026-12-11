use super::clippy_unanswered;

#[test]
fn clippy_unanswered_counts_records() {
    let pair = concat!(
        "{\"reason\":\"compiler-message\",\"message\":{\"code\":{\"code\":\"a_b\"}}}\n",
        "{\"reason\":\"compiler-message\",\"message\":{\"code\":{\"code\":\"x\"}}}\r\n",
        "{\"reason\":\"build-finished\",\"success\":true}\n",
    );
    let warning = r#"{"reason":"compiler-message","message":{"code":{"code":"é"},"level":"warning"}}"#;
    for (label, stdout, checks, expected) in [
        ("all", warning, &["warnings"][..], 0),
        ("whole line", pair, &["a-b"], 63),
        ("two checks", pair, &["x", "a-b"], 0),
        ("unreadable", "not JSON", &["x"], 0),
        ("unicode", warning, &["x"], 79),
    ] {
        assert_eq!(clippy_unanswered(stdout, checks), expected, "{label}");
    }
}
