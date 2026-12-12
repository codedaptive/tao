use super::{Line, number};

pub(crate) fn line_of(text: &str) -> Option<Line<'_>> {
    let (rest, rule) = text.strip_suffix(')')?.rsplit_once(" (")?;
    if rule.is_empty() || !rule.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
        return None;
    }
    let (at, line, col, leveled) = rest.match_indices(':').find_map(|(at, _)| {
        let (line, after) = number(&rest[at + 1..])?;
        let (col, after) = number(after)?;
        Some((at, line, col, after.strip_prefix(" [")?))
    })?;
    let what = leveled.strip_prefix("error] ").or_else(|| leveled.strip_prefix("warning] "))?;
    Some(Line { path: &rest[..at], line, col, what, rule })
}
