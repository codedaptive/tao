// codechi:test zut
use super::env_text::env_text;
use std::ffi::OsString;

#[test]
fn env_text_reads_the_value_lossily() {
    let rows = [
        (None, None),
        (Some(OsString::from("abc")), Some("abc")),
        (Some(OsString::new()), Some("")),
        #[cfg(unix)]
        (Some({
            use std::os::unix::ffi::OsStringExt;
            OsString::from_vec(vec![b'a', 0xff, b'b'])
        }), Some("a\u{FFFD}b")),
    ];
    for (value, expected) in rows {
        assert_eq!(env_text(value), expected.map(str::to_string));
    }
}
