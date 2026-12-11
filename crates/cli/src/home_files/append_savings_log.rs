//! `append_savings_log`: adds one line to the savings log under the home folder.

use std::path::Path;

use super::append_log;

/// Appends `line` and a newline, as one `write_all`, to `<home>/.local/state/cctao/savings.jsonl`, making missing
/// folders, after rotating the log to `savings.jsonl.1` when the line would take it past `log_bytes` (`append_log`).
/// A symbolic link (on Windows, any reparse point) or the wrong kind of entry at `.local`, `.local/state`,
/// `.local/state/cctao` or `savings.jsonl` is refused and nothing is written; `try_append_under_home` has the checks and
/// what they do not catch. Does nothing when there is no home folder; any failure is silent.
pub fn append_savings_log(home: Option<&Path>, line: &str, log_bytes: u64) {
    append_log(home, &[".local", "state", "cctao"], "savings.jsonl", line, log_bytes);
}
