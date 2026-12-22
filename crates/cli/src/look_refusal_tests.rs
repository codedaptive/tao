// codechi:test zut
use super::look_refusal::look_refusal;

#[test]
fn look_refusal_puts_reparse_first() {
    for (name, want_folder, is_symlink, is_dir, is_file, reparse, expected) in [
        ("plain file", false, false, false, true, false, None),
        ("plain folder", true, false, true, false, false, None),
        ("reparse file", false, false, false, true, true, Some("is a reparse point")),
        ("reparse symlink", false, true, false, true, true, Some("is a reparse point")),
        ("reparse folder", true, false, true, false, true, Some("is a reparse point")),
        ("file symlink", false, true, false, false, false, Some("is a symbolic link")),
        ("folder symlink", true, true, false, false, false, Some("is a symbolic link")),
        ("folder wanted file", false, false, true, false, false, Some("is not a file")),
        ("file wanted folder", true, false, false, true, false, Some("is not a folder")),
        ("neither wanted file", false, false, false, false, false, Some("is not a file")),
    ] {
        assert_eq!(look_refusal(want_folder, is_symlink, is_dir, is_file, reparse), expected, "{name}");
    }
}
