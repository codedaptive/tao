//! `ProbeFailure::matches`: whether a text is one `ProbeFailure`'s `Display` gives. Its unit tests are in
//! probe_failure_matches_tests.rs.

use crate::probe_failure::ProbeFailure;

impl ProbeFailure {
    /// Whether `text` is one `Display` can give: any variant's text, whatever error, program, args or code it holds.
    pub fn matches(text: &str) -> bool {
        text == "not installed" || text == "no version printed" || text.starts_with("no answer: ") || is_failed(text)
    }
}

/// Whether `text` is `Failed`'s: a backquoted command, then ` failed with exit ` and `None` or `Some(<i32>)`.
fn is_failed(text: &str) -> bool {
    let Some((command, code)) = text.strip_prefix('`').and_then(|rest| rest.rsplit_once("` failed with exit ")) else {
        return false;
    };
    let some_code = code.strip_prefix("Some(").and_then(|c| c.strip_suffix(')'));
    !command.is_empty() && (code == "None" || some_code.is_some_and(|c| c.parse::<i32>().is_ok()))
}
