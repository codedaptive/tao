// codechi:test zut
use super::escaped_writer::EscapedWriter;
use super::failing_out::FailingOut;
use std::io::Write;

#[test]
fn control_escape_writer_rows() {
    for (name, input, length, flush, expected) in [
        ("escape", &b"\x1b"[..], 1, false, "\\u{1b}"),
        ("csi", &b"\xc2\x9b"[..], 2, false, "\\u{9b}"),
        ("invalid", &b"\xff"[..], 1, false, "\u{FFFD}"),
        ("write length", &b"a\x1b"[..], 2, false, "a\\u{1b}"),
        ("flush", &b"a"[..], 1, true, "a"),
    ] {
        let mut out = Vec::new();
        let mut writer = EscapedWriter { inner: &mut out };
        assert_eq!(writer.write(input).unwrap(), length, "{name}");
        if flush {
            writer.flush().unwrap();
        }
        assert_eq!(out, expected.as_bytes(), "{name}");
    }
}

#[test]
fn control_escape_writer_returns_inner_error() {
    let mut out = FailingOut::after(0);
    let error = EscapedWriter { inner: &mut out }.write_all(b"x").unwrap_err();
    assert_eq!(error.to_string(), "disk full");
}
