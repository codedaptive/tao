// codechi:test zut
//! Unit tests for reopen_followed.rs: an entry whose attributes carry a reparse point is opened again; a plain file and a
//! file with other attributes are not.

use crate::reopen_followed::reopen_followed;

#[test]
fn reopen_followed_cases() {
    let rows = [
        ("OneDrive or compressed: reparse point", 0x400, true),
        ("reparse point folder", 0x410, true),
        ("plain file", 0, false),
        ("FILE_ATTRIBUTE_NORMAL", 0x80, false),
    ];
    let mut failed = Vec::new();
    for (name, attributes, want) in rows {
        if reopen_followed(attributes) != want {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
