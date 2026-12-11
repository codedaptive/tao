//! `not_read_line`: `cctao check`'s one stderr line naming the ruff settings files no run reads.

use super::RuffNotRead;

/// `cctao: warning: ruff settings not read: <unread, joined ", "> (ruff reads only <passed, joined ", "> under
/// --config)`, or `(ruff runs with --isolated)` in the brackets when no run passed a settings file
/// (SPEC-engine-settings, "The settings file passed"); no trailing newline. None when nothing is unread.
pub(crate) fn not_read_line(found: &RuffNotRead) -> Option<String> {
    if found.unread.is_empty() {
        return None;
    }
    let reads = if found.passed.is_empty() {
        "ruff runs with --isolated".to_string()
    } else {
        format!("ruff reads only {} under --config", found.passed.join(", "))
    };
    Some(format!("cctao: warning: ruff settings not read: {} ({reads})", found.unread.join(", ")))
}
