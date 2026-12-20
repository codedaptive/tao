use super::messages;
use crate::answered_chars::answered_chars;
use procio::Output;

pub(crate) fn mypy_answered(out: &Output, checks: &[&str]) -> usize {
    let stdout = String::from_utf8_lossy(&out.stdout);
    let Ok(records) = messages(out, &stdout, checks) else {
        return 0;
    };
    answered_chars(records.into_iter().map(|(line, message)| (line, Some(message.answers(checks)))))
}
