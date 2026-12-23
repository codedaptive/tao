// codechi:test zut
use super::shebang_line;

#[test]
fn first_line_up_to_256_bytes() {
    let mut terminated = [b'x'; 257];
    terminated[256] = b'\n';
    let cases: [(&[u8], Option<&[u8]>); 6] = [
        (b"#!/bin/sh\necho", Some(b"#!/bin/sh")),
        (b"no newline", Some(b"no newline")),
        (b"", Some(b"")),
        (&terminated, Some(&[b'x'; 256])),
        (&[b'x'; 257], None),
        (b"\nrest", Some(b"")),
    ];
    for (head, expected) in cases {
        assert_eq!(shebang_line(head), expected, "head: {head:?}");
    }
}
