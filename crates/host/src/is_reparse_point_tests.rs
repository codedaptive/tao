// codechi:test zut
use crate::is_reparse_point::is_reparse_point;

#[test]
fn is_reparse_point_cases() {
    let mut failed = Vec::new();
    for (name, attributes, expected) in [
        ("zero", 0, false),
        ("reparse point", 0x400, true),
        ("reparse folder", 0x10 | 0x400, true),
        ("folder", 0x10, false),
        ("archive", 0x20, false),
        ("all bits", u32::MAX, true),
        ("all but reparse", !0x400, false),
    ] {
        if is_reparse_point(attributes) != expected {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
