use std::ops::Range;

pub(crate) fn ranges_hold(ranges: &[Range<u32>], line: u32) -> bool {
    ranges.iter().any(|range| range.contains(&line))
}
