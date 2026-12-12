use super::LineRef;
use regex::Regex;

pub(crate) fn line_refs_in(line: &str, pattern: &Regex) -> Vec<LineRef> {
    pattern.captures_iter(line).filter_map(|parts| {
        let start = parts.get(1)?.start();
        Some(LineRef {
            text: line[start..parts.get(0)?.end()].to_owned(),
            path: parts[1].to_owned(),
            first: parts[2].parse().unwrap_or(u64::MAX),
            last: parts.get(3).map(|m| m.as_str().parse().unwrap_or(u64::MAX)),
        })
    }).collect()
}
