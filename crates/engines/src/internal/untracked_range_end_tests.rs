// codechi:test zut
use super::untracked_range_end::untracked_range_end;

#[test]
fn untracked_range_end_cases() {
    for (lines, expected) in [
        (0, Some(1)),
        (1, Some(2)),
        ((u32::MAX - 1) as usize, Some(u32::MAX)),
        (u32::MAX as usize, None),
        (usize::MAX, None),
    ] {
        assert_eq!(untracked_range_end(lines), expected, "lines = {lines}");
    }
}
