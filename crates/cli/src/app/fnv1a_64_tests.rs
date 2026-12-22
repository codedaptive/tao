// codechi:test zut
use super::fnv1a_64::fnv1a_64;

#[test]
fn fnv1a_vectors() {
    for (bytes, expected) in [
        (&b""[..], 0xcbf29ce484222325),
        (&b"a"[..], 0xaf63dc4c8601ec8c),
        (&b"foobar"[..], 0x85944171f73967e8),
    ] {
        assert_eq!(fnv1a_64(bytes), expected, "{bytes:?}");
    }
}
