//! The table header lines of a TOML text, found line by line without parsing the whole text.

use super::super::header_path::header_path;
use super::header_line::HeaderLine;

/// Every header line of `text`, in order. A line inside a multi-line value can look like one; the callers check
/// their result by parsing, so such a line makes them refuse rather than cut wrongly.
pub(super) fn header_lines(text: &str) -> Vec<HeaderLine> {
    let mut lines = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        lines.push((start, line));
        start += line.len();
    }
    let mut headers = Vec::new();
    for (index, &(start, line)) in lines.iter().enumerate() {
        let Some((path, _)) = header_path(line) else { continue };
        let lead = lines[..index]
            .iter()
            .rev()
            .take_while(|(_, above)| above.trim_start().starts_with('#'))
            .last()
            .map_or(start, |&(above, _)| above);
        headers.push(HeaderLine { start, lead, trimmed: line.trim().to_string(), path });
    }
    headers
}
