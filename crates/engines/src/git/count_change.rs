use super::{Counts, TestRatio};
use rules::{RelPath, Rule};
use std::ops::Range;

pub(crate) fn count_change(rule: &Rule, ratio: &TestRatio, files: &[(RelPath, Vec<Range<u32>>)]) -> Counts {
    let mut counts = Counts { test: 0, code: 0, top_test: None };
    let mut top_lines = 0;
    for (path, ranges) in files.iter().filter(|(path, _)| rule.applies(path)) {
        let lines = ranges.iter().map(|r| r.end.saturating_sub(r.start)).fold(0, u32::saturating_add);
        if !ratio.test_paths.matches(path) {
            counts.code = counts.code.saturating_add(lines);
            continue;
        }
        counts.test = counts.test.saturating_add(lines);
        let first = ranges.iter().map(|r| r.start).min();
        let beats = match &counts.top_test {
            None => lines > 0,
            Some((top, _)) => lines > top_lines || (lines == top_lines && path < top),
        };
        if let (true, Some(first)) = (beats, first) {
            counts.top_test = Some((path.clone(), first));
            top_lines = lines;
        }
    }
    counts
}
