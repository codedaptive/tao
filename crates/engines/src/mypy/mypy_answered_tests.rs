// codechi:test zut
use super::mypy_answered;

#[test]
fn mypy_answered_records() {
    let one = r#"{"severity":"error","code":"a"}"#;
    let pair = r#"{"severity":"error","code":"a"}
{"severity":"error","code":"é"}"#;
    let note = r#"{"severity":"note","code":"a"}"#;
    for (label, stdout, checks, expected) in [
        ("error", one, &["a"][..], 31),
        ("newline", pair, &["a"], 32),
        ("unicode", pair, &["é"], 31),
        ("both", pair, &["a", "é"], 63),
        ("note", note, &["a"], 0),
        ("no match", pair, &["other"], 0),
        ("unreadable", "bad", &["a"], 0),
    ] {
        assert_eq!(mypy_answered(stdout, checks), expected, "{label}");
    }
}
