use super::{code_of, finding_of};
use crate::answered_chars::answered_chars;

pub(crate) fn vulture_answered(stdout: &str, checks: &[&str]) -> usize {
    answered_chars(stdout.split_inclusive('\n').filter_map(|line| {
        let text = line.lines().next().unwrap_or_default();
        if text.is_empty() {
            return None;
        }
        let answer = finding_of(text).and_then(|(_, _, what)| code_of(what)).map(|code| checks.contains(&code));
        Some((line, answer))
    }))
}
