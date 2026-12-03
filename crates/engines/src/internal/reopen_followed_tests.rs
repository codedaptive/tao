//! ZUT for reopen_followed.rs: a reparse point that is not a link is opened again; a link, a plain file and a file
//! with other attributes are not.

use crate::reopen_followed::reopen_followed;

#[test]
fn reopen_followed_cases() {
    let rows = [
        ("OneDrive or compressed: reparse point, not a link", 0x400, false, true),
        ("symbolic link or junction", 0x400, true, false),
        ("plain file", 0, false, false),
        ("FILE_ATTRIBUTE_NORMAL", 0x80, false, false),
    ];
    let mut failed = Vec::new();
    for (name, attributes, is_symlink, want) in rows {
        if reopen_followed(attributes, is_symlink) != want {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
