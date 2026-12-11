//! `params_lines`: the `ignore` and `per_file_ignores` param lines of a rule or override.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use std::collections::BTreeMap;

use super::glob_table_text::glob_table_text;
use super::list_text::list_text;

/// `<prefix>ignore = [...]` when `ignore` has entries, then `<prefix>per_file_ignores = { ... }` when
/// `per_file_ignores` has any; `prefix` is `params.` in a rule's own table.
pub(super) fn params_lines(
    prefix: &str,
    ignore: &[String],
    per_file_ignores: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let mut lines = Vec::new();
    if !ignore.is_empty() {
        lines.push(format!("{prefix}ignore = {}", list_text(ignore)));
    }
    if !per_file_ignores.is_empty() {
        lines.push(format!("{prefix}per_file_ignores = {}", glob_table_text(per_file_ignores)));
    }
    lines
}
