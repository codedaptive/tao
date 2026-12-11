//! `above_newest`: whether a version is above the newest of an entry's tested lines.

/// Whether `version` is above the newest of `lines`. Both are split on `.` and compared part by part as numbers, so
/// `0.170.1` is above `0.17` (`line_of`'s text match only says a version is not in the line, not on which side of it it
/// lies). The newest line is the highest by that compare, whatever the list order; a line with a part that is not a
/// plain decimal number is never it. Every part of the version must be a plain decimal number; only its first parts, as
/// many as the newest line has, are compared. Not above: no lines, a version with a part that is not a plain decimal
/// number (`0.18.0-dev`), or one with fewer parts than the newest line (`0` against `0.17`). A version the rule cannot
/// compare is never called above, so the engine stays not available and is not run untested on a guess.
pub(crate) fn above_newest(lines: &[&str], version: &str) -> bool {
    let Some(newest) = lines.iter().filter_map(|line| numbers(line)).max() else {
        return false;
    };
    numbers(version).is_some_and(|parts| parts.len() >= newest.len() && parts[..newest.len()] > newest[..])
}

/// Each `.`-separated part of `text` as a number; `None` when any part is not a plain decimal number (`u64::parse`
/// alone would take a leading `+`).
fn numbers(text: &str) -> Option<Vec<u64>> {
    text.split('.').map(|part| part.bytes().all(|byte| byte.is_ascii_digit()).then_some(part)?.parse().ok()).collect()
}
