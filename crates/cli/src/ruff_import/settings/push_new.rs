//! `push_new`: append to a list the items it does not hold yet.
//! Covered by import_rule_text_tests.rs (through import_rule_text) and split_ruff_settings_tests.rs (through
//! split_ruff_settings).

/// Appends each of `items` to `list` unless `list` already holds it, so the list keeps first-seen order.
pub(super) fn push_new(list: &mut Vec<String>, items: impl IntoIterator<Item = String>) {
    for item in items {
        if !list.contains(&item) {
            list.push(item);
        }
    }
}
