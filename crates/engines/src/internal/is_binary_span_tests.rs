// codechi:test zut
use crate::is_binary_span::is_binary_span;

#[test]
fn only_a_nul_in_the_first_8000_bytes_marks_binary() {
    let mut inside = [b'x'; 8000];
    inside[7999] = 0;
    let mut outside = [b'x'; 8001];
    outside[8000] = 0;
    for (bytes, expected) in [
        (b"".as_slice(), false),
        (b"text", false),
        (b"\0", true),
        (&inside, true),
        (&outside, false),
    ] {
        assert_eq!(is_binary_span(bytes), expected, "length {}", bytes.len());
    }
}
