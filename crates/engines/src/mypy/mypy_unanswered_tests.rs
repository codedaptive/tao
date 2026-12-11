use super::mypy_unanswered;

#[test]
fn mypy_unanswered_records() {
    let one = r#"{"severity":"error","code":"a"}"#;
    let pair = r#"{"severity":"error","code":"a"}
{"severity":"error","code":"é"}"#;
    let note = r#"{"severity":"note","code":"a"}"#;
    for (label, stdout, checks, expected) in [
        ("all answer", one, &["a"][..], 0),
        ("including newline", pair, &["é"], 32),
        ("either", pair, &["a", "é"], 0),
        ("unreadable", "bad", &["a"], 0),
        ("unicode without newline", pair, &["a"], 31),
        ("note", note, &["a"], 30),
    ] {
        assert_eq!(mypy_unanswered(stdout, checks), expected, "{label}");
    }
}
