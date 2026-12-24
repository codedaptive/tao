// codechi:test zut
use super::read_message;

#[test]
fn read_message_decodes_json_lines() {
    let error = r#"{"file":"a.py","line":1,"column":0,"message":"bad type","severity":"error","code":"assignment"}"#;
    let note = r#"{"file":"a.py","line":2,"column":1,"message":"details","severity":"note"}"#;
    for (line, expected) in [
        (error, Some("bad type")),
        (note, Some("details")),
        ("not JSON", None),
        (r#"{"line":1,"column":0,"message":"missing file","severity":"error"}"#, None),
        (r#"{"file":"a.py","line":"1","column":0,"message":"string line","severity":"error"}"#, None),
    ] {
        assert_eq!(read_message(line).ok().map(|m| m.message).as_deref(), expected, "{line}");
    }
}
