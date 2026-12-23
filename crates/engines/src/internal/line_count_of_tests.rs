// codechi:test zut
use crate::line_count_of::line_count_of;

#[test]
fn counts_newlines_and_an_unterminated_last_line() {
    for (bytes, expected) in [
        (b"".as_slice(), 0),
        (b"a", 1),
        (b"a\n", 1),
        (b"a\nb", 2),
        (b"\n\n", 2),
        (b"a\r\nb\r\n", 2),
    ] {
        assert_eq!(line_count_of(bytes), expected, "{bytes:?}");
    }
}
