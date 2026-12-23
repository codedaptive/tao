use super::line_of;
use crate::answered_chars::answered_chars;

pub(crate) fn yamllint_answered(stdout: &str, checks: &[&str]) -> usize {
    answered_chars(stdout.split_inclusive('\n').filter_map(|line| {
        let text = line.lines().next().unwrap_or_default();
        if text.is_empty() {
            return None;
        }
        Some((line, line_of(text).map(|found| checks.contains(&found.rule))))
    }))
}
