//! `string_list`: a TOML value read as a list of strings.
//! Covered by import_rule_text_tests.rs (through import_rule_text) and split_ruff_settings_tests.rs (through
//! split_ruff_settings).

/// The strings of `value` when it is an array of strings; None otherwise.
pub(super) fn string_list(value: &toml::Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|item| item.as_str().map(str::to_string)).collect()
}
