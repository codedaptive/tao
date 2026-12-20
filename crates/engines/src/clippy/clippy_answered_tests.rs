// codechi:test zut
use super::clippy_answered;

#[test]
fn clippy_answered_counts_records() {
    let a = r#"{"reason":"compiler-message","message":{"message":"","spans":[],"code":{"code":"a_b"}}}"#;
    let x = r#"{"reason":"compiler-message","message":{"message":"","spans":[],"code":{"code":"x"}}}"#;
    let unicode = r#"{"reason":"compiler-message","message":{"message":"","spans":[],"code":{"code":"é"}}}"#;
    let finished = r#"{"reason":"build-finished","success":true}"#;
    let pair = format!("{a}\n{x}\r\n{finished}\n");
    let invalid = r#"{"reason":"compiler-message","message":{"message":"","code":{"code":"a_b"}}}"#;
    let rejected = r#"{"reason":"compiler-message","message":{"message":"unknown lint `a_b`","spans":[],"code":{"code":"E0602"}}}"#;
    for (label, stdout, checks, expected) in [
        ("none", pair.clone(), &["other"][..], 0),
        ("whole line", pair.clone(), &["a-b"], 88),
        ("two checks", pair, &["x", "a-b"], 175),
        ("unreadable", format!("bad\n{finished}"), &["x"], 0),
        ("counted then unreadable rejects the output", format!("{a}\n{invalid}\n{a}\n{finished}"), &["a-b"], 0),
        ("unicode", format!("{finished}\n{unicode}"), &["é"], 85),
        ("finished", finished.to_string(), &["warnings"], 0),
        ("no build-finished", a.to_string(), &["a-b"], 0),
        ("build failed", format!("{a}\n{{\"reason\":\"build-finished\",\"success\":false}}"), &["a-b"], 0),
        ("not taken", format!("{a}\n{rejected}\n{finished}"), &["a-b"], 0),
    ] {
        assert_eq!(clippy_answered(&stdout, checks), expected, "{label}");
    }
}
