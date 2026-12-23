use super::clippy_records;
use crate::answered_chars::answered_chars;

pub(crate) fn clippy_answered(stdout: &str, checks: &[&str]) -> usize {
    let Ok(records) = clippy_records(stdout, checks) else { return 0 };
    answered_chars(records.into_iter().map(|(line, record)| (line, Some(record.answers(checks)))))
}
