use ports::LineRange;

pub(super) fn line_range(value: ccvcslib::LineRange) -> LineRange {
    LineRange {
        start: value.start,
        end: value.end,
    }
}
