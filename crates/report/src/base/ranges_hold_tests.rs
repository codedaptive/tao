// codechi:test zut

use super::ranges_hold;
use std::ops::Range;

#[test]
fn ranges_hold_a_line_in_a_half_open_range() {
    let rows: Vec<(&str, Vec<Range<u32>>, u32, bool)> = vec![
        ("a line inside a range", vec![10..20], 15, true),
        ("the range start is kept", vec![10..20], 10, true),
        ("the half-open end is dropped", vec![10..20], 20, false),
        ("a line in the second range", vec![1..3, 40..42], 41, true),
        ("a line between two ranges", vec![1..3, 40..42], 5, false),
        ("no ranges", vec![], 1, false),
    ];
    for (name, ranges, line, expected) in rows {
        assert_eq!(ranges_hold(&ranges, line), expected, "{name}");
    }
}
