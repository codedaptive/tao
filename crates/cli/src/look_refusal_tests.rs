// codechi:test zut
use super::look_refusal::look_refusal;
use crate::look_why::LookWhy;

#[test]
fn look_refusal_puts_reparse_first() {
    for (name, want_folder, is_symlink, is_dir, is_file, attributes, expected) in [
        ("plain file", false, false, false, true, 0, None),
        ("plain folder", true, false, true, false, 0, None),
        ("reparse file", false, false, false, true, 0x400, Some(LookWhy::ReparsePoint)),
        ("reparse symlink", false, true, false, true, 0x400, Some(LookWhy::ReparsePoint)),
        ("reparse folder", true, false, true, false, 0x400, Some(LookWhy::ReparsePoint)),
        ("other attributes", true, false, true, false, 0x30, None),
        ("reparse with other attributes", true, false, true, false, 0x410, Some(LookWhy::ReparsePoint)),
        ("reparse symlink wrong kind", false, true, false, false, 0x400, Some(LookWhy::ReparsePoint)),
        ("file symlink", false, true, false, false, 0, Some(LookWhy::SymbolicLink)),
        ("folder symlink", true, true, false, false, 0, Some(LookWhy::SymbolicLink)),
        ("folder wanted file", false, false, true, false, 0, Some(LookWhy::NotAFile)),
        ("file wanted folder", true, false, false, true, 0, Some(LookWhy::NotAFolder)),
        ("neither wanted file", false, false, false, false, 0, Some(LookWhy::NotAFile)),
    ] {
        assert_eq!(look_refusal(want_folder, is_symlink, is_dir, is_file, attributes), expected, "{name}");
    }
}
