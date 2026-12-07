//! `record_by_hand_next`: the `next:` line when uninstall fails, after the binary is gone, before the record is removed.

use std::path::Path;

/// Names the record and every folder in `left`, in the order given, joined by ", ": the binary is already gone, so
/// the record and the folders it lists are all that remain, and a recorded folder such as `.local` may hold other
/// tools' files, so each is removed only if it is empty. With no folder left the line ends at `by hand.`
pub(super) fn record_by_hand_next(record: &Path, left: &[&Path]) -> String {
    if left.is_empty() {
        return format!("Fix the cause above, then remove {} by hand.", record.display());
    }
    let names: Vec<String> = left.iter().map(|dir| dir.display().to_string()).collect();
    format!(
        "Fix the cause above, then remove {} by hand, and each of these folders only if it is empty: {}.",
        record.display(),
        names.join(", ")
    )
}
