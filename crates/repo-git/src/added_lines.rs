use super::line_range::line_range;
use ports::AddedLines;

pub(super) fn added_lines(value: ccvcslib::AddedLines) -> AddedLines {
    AddedLines {
        path: value.path,
        lines: value.lines.into_iter().map(line_range).collect(),
    }
}
