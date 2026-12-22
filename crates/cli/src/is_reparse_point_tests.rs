// codechi:test zut
//! Unit tests for is_reparse_point.rs: the reparse-point bit (0x400) read from a set of Windows file attributes.

use super::is_reparse_point::is_reparse_point;

#[test]
fn is_reparse_point_reads_the_reparse_attribute_bit() {
    let rows: [(&str, u32, bool); 4] = [
        ("reparse point alone", 0x400, true),
        ("reparse point and archive", 0x420, true),
        ("archive alone", 0x20, false),
        ("no attributes", 0, false),
    ];
    for (case, attributes, expected) in rows {
        assert_eq!(is_reparse_point(attributes), expected, "{case}");
    }
}
