// codechi:test zut
use crate::text_line_count::text_line_count;

#[test]
fn text_line_count_cases() {
    let mut boundary = vec![b'x'; 8001];
    boundary[8000] = 0;
    let mut inside = boundary.clone();
    inside[7999] = 0;
    for (bytes, expected) in [
        (b"".as_slice(), Some(0)), (b"\n", Some(1)), (b"a\nb\n", Some(2)), (b"a\nb", Some(2)),
        (b"a\0b", None), (&inside, None), (&boundary, Some(1)),
    ] {
        assert_eq!(text_line_count(bytes), expected, "{} bytes", bytes.len());
    }
}
