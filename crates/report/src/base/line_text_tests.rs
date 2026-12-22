// codechi:test zut
use super::line_text;

#[test]
fn extracts_line_text() {
    for (name, bytes, line, expected) in [
        ("first line", b"first\nsecond\n".as_slice(), 1, b"first".as_slice()),
        ("crlf line drops carriage return", b"first\r\nsecond\r\n".as_slice(), 2, b"second".as_slice()),
        ("past the end", b"first\nsecond".as_slice(), 3, b"".as_slice()),
        ("line zero", b"first\nsecond".as_slice(), 0, b"".as_slice()),
    ] {
        assert_eq!(line_text(bytes, line), expected, "{name}");
    }
}
