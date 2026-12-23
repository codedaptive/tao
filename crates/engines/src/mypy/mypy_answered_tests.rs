// codechi:test zut
use super::mypy_answered;
use procio::Output;

#[test]
fn mypy_answered_records() {
    let one = r#"{"file":"a","line":1,"column":0,"message":"","severity":"error","code":"a"}"#;
    let unicode = r#"{"file":"a","line":1,"column":0,"message":"","severity":"error","code":"é"}"#;
    let note = r#"{"file":"a","line":1,"column":0,"message":"","severity":"note","code":"a"}"#;
    let syntax = r#"{"file":"a","line":1,"column":0,"message":"","severity":"error","code":"syntax"}"#;
    let pair = format!("{one}\n{unicode}");
    for (label, code, stdout, checks, expected) in [
        ("error exit 0", Some(0), one.to_string(), &["a"][..], 75),
        ("newline exit 1", Some(1), pair.clone(), &["a"], 76),
        ("unicode", Some(1), pair.clone(), &["é"], 75),
        ("both", Some(1), pair.clone(), &["a", "é"], 151),
        ("note", Some(1), note.to_string(), &["a"], 0),
        ("no match", Some(1), pair, &["other"], 0),
        ("unreadable", Some(1), "bad".to_string(), &["a"], 0),
        ("counted then unreadable", Some(1), format!("{one}\nbad\n{one}"), &["a"], 0),
        ("blocking exit 2", Some(2), one.to_string(), &["a"], 0),
        ("syntax exit 2", Some(2), syntax.to_string(), &["syntax"], 80),
        ("syntax and other checks exit 2", Some(2), syntax.to_string(), &["syntax", "a"], 0),
    ] {
        let out = Output { code, stdout: stdout.into_bytes(), stderr: Vec::new() };
        assert_eq!(mypy_answered(&out, checks), expected, "{label}");
    }
}
