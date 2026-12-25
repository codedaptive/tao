// codechi:test zut
use super::{Code, Message, Record};

#[test]
fn record_answers_any_requested_check_with_a_code() {
    for (message, checks, expected) in [
        (Some((Some("a_b"), "error")), &["x", "a-b"][..], true),
        (Some((Some("a_b"), "warning")), &["x"], false),
        (Some((Some("x"), "warning")), &["warnings"], true),
        (Some((Some("x"), "note")), &["warnings"], false),
        (Some((None, "warning")), &["warnings"], false),
        (None, &["warnings"], false),
        (None, &["a-b"], false),
    ] {
        let record = Record {
            reason: "compiler-message".into(),
            package_id: None,
            success: None,
            message: message.map(|(code, level)| Message {
                message: String::new(),
                level: level.into(),
                code: code.map(|code| Code { code: code.into() }),
                spans: vec![],
            }),
        };
        assert_eq!(record.answers(checks), expected, "{message:?} {checks:?}");
    }
}
