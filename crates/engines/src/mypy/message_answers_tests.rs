// codechi:test zut
use super::Message;

#[test]
fn answers_requires_a_checked_error() {
    for (severity, code, expected) in [
        ("error", Some("syntax"), true),
        ("note", Some("syntax"), false),
        ("error", None, false),
        ("error", Some("assignment"), false),
    ] {
        let message = Message {
            file: "a.py".into(), line: 1, column: 0, message: String::new(),
            severity: severity.into(), code: code.map(String::from),
        };
        assert_eq!(message.answers(&["syntax"]), expected, "{severity} {code:?}");
    }
}
