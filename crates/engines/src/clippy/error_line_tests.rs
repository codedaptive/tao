// codechi:test zut
use super::{error_line, Message};

#[test]
fn error_line_writes_what_the_message_has() {
    let primary = r#"{"file_name":"src/a.rs","line_start":3,"column_start":5,"is_primary":true}"#;
    let later = r#"{"file_name":"src/c.rs","line_start":7,"column_start":9,"is_primary":true}"#;
    let other = r#"{"file_name":"src/b.rs","line_start":1,"column_start":2,"is_primary":false}"#;
    let code = r#"{"code":"E0425"}"#;
    for (row, spans, code, level, message, expected) in [
        ("span and code", primary.into(), code, "error", "no `a`", "m01: src/a.rs:3:5: error[E0425]: no `a`"),
        (
            "first primary span",
            format!("{other},{primary},{later}"),
            code,
            "error",
            "no `a`",
            "m01: src/a.rs:3:5: error[E0425]: no `a`",
        ),
        ("no spans", String::new(), code, "error", "no `a`", "m01: error[E0425]: no `a`"),
        ("no primary span", other.into(), code, "error", "no `a`", "m01: error[E0425]: no `a`"),
        ("no code", primary.into(), "null", "error", "no `a`", "m01: src/a.rs:3:5: error: no `a`"),
        ("neither", String::new(), "null", "error", "no `a`", "m01: error: no `a`"),
        ("multi-line message", String::new(), "null", "error", r"one\ntwo", "m01: error: one"),
        ("longer level", String::new(), "null", "error: internal compiler error", "ice", "m01: error: ice"),
    ] {
        let json = format!(r#"{{"message":"{message}","level":"{level}","code":{code},"spans":[{spans}]}}"#);
        let message: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(error_line("m01", &message), expected, "{row}");
    }
}
