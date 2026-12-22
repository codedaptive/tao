// codechi:test zut
//! Tests for import_hash.rs: the prefix and the 16 hex digits, on FNV-1a 64's published vectors.

use super::import_hash::import_hash;

#[test]
fn import_hash_rows() {
    for (bytes, want) in [
        (&b""[..], "fnv1a64:cbf29ce484222325"),
        (&b"a"[..], "fnv1a64:af63dc4c8601ec8c"),
        (&b"foobar"[..], "fnv1a64:85944171f73967e8"),
    ] {
        assert_eq!(import_hash(bytes), want, "{bytes:?}");
    }
}
