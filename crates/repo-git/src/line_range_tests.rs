// codechi:test zut
use super::line_range::line_range;

#[test]
fn maps_line_range() {
    for (input, expected) in [
        (
            ccvcslib::LineRange { start: 1, end: 2 },
            ports::LineRange { start: 1, end: 2 },
        ),
        (
            ccvcslib::LineRange { start: 10, end: 45 },
            ports::LineRange { start: 10, end: 45 },
        ),
    ] {
        assert_eq!(line_range(input), expected);
    }
}
