// codechi:test zut
use super::read_record;

#[test]
fn read_record_keeps_only_compiler_messages() {
    for (line, expected) in [
        ("bad", None),
        (r#"{"reason":"artifact","message":{"message":"x","spans":[]}}"#, Some(None)),
        (r#"{"reason":"compiler-message","message":{"message":"x","spans":[]}}"#, Some(Some("x"))),
    ] {
        let record = read_record(line);
        assert_eq!(record.as_ref().map(|r| r.message.as_ref().map(|m| m.message.as_str())), expected, "{line}");
    }
}
