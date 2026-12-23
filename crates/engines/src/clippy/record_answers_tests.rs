// codechi:test zut
use super::{Code, Message, Record};

#[test]
fn record_answers_any_requested_check_with_a_code() {
    for (code, level, checks, expected) in [
        (Some("a_b"), "error", &["x", "a-b"][..], true),
        (Some("a_b"), "warning", &["x"], false),
        (Some("x"), "warning", &["warnings"], true),
        (Some("x"), "note", &["warnings"], false),
        (None, "warning", &["warnings"], false),
    ] {
        let record = Record {
            reason: "compiler-message".into(),
            success: None,
            message: Some(Message {
                message: String::new(),
                level: level.into(),
                code: code.map(|code| Code { code: code.into() }),
                spans: vec![],
            }),
        };
        assert_eq!(record.answers(checks), expected, "{code:?} {level} {checks:?}");
    }
}
