use super::RuffNotRead;

pub(crate) fn not_read_line(found: &RuffNotRead) -> Option<String> {
    if !found.completed || found.unread.is_empty() {
        return None;
    }
    let reads = if found.passed.is_empty() {
        "ruff runs with --isolated".to_string()
    } else {
        format!("ruff reads only {} under --config", found.passed.join(", "))
    };
    Some(format!("cctao: warning: ruff settings not read: {} ({reads})", found.unread.join(", ")))
}
