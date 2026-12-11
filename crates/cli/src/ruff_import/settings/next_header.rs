//! `next_header`: where a table's span ends.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use super::super::header_path::header_path;

/// The index of the first header line after `from` in `lines`, or `lines.len()` when none follows: the table whose
/// header is at `from` spans `from` up to it.
pub(super) fn next_header(lines: &[String], from: usize) -> usize {
    (from + 1..lines.len()).find(|&i| header_path(&lines[i]).is_some()).unwrap_or(lines.len())
}
