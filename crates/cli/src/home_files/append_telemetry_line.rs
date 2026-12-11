//! `append_telemetry_line`: adds one line to a repository's telemetry file under the home folder.
//! Tested in tests/world/telemetry_real.rs (a link refused, two worktrees appending to one file); its rotation through
//! `append_log`, which app/integration/state_bound_tests.rs covers for the savings log.

use std::path::Path;

use super::append_log;

/// Appends `line` and a newline, as one `write_all`, to `<home>/.local/state/cctao/telemetry/<root>.jsonl`, where
/// `root` is the id of HEAD's first-parent root commit, making missing folders, after rotating the file to
/// `<root>.jsonl.1` when the line would take it past `log_bytes` (`append_log`). A symbolic link (on Windows, any
/// reparse point) or the wrong kind of entry on that path is refused and nothing is written;
/// `try_append_under_home` has the checks. Does nothing when there is no home folder; any failure is silent.
pub(crate) fn append_telemetry_line(home: Option<&Path>, root: &str, line: &str, log_bytes: u64) {
    append_log(home, &[".local", "state", "cctao", "telemetry"], &format!("{root}.jsonl"), line, log_bytes);
}
