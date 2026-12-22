// codechi:test zut
use super::detekt_raw_chars;

#[test]
fn detekt_raw_chars_excludes_console_text() {
    for (counted, console, expected) in [
        (Some(10), "café", Some(6)),
        (Some(10), "", Some(10)),
        (None, "text", None),
        (Some(2), "text", Some(0)),
    ] {
        assert_eq!(detekt_raw_chars(counted, console.as_bytes()), expected, "{counted:?} {console:?}");
    }
}
