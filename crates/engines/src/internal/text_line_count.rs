use crate::is_binary_span::is_binary_span;
use crate::line_count_of::line_count_of;

pub(crate) fn text_line_count(bytes: &[u8]) -> Option<usize> {
    (!is_binary_span(bytes)).then(|| line_count_of(bytes))
}
