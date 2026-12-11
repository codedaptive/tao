//! `list_text`: a list of codes written as a TOML array.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use super::toml_string::toml_string;

/// `["E501", "F401"]`: each code as a TOML string, in the order given.
pub(super) fn list_text(codes: &[String]) -> String {
    format!("[{}]", codes.iter().map(|code| toml_string(code)).collect::<Vec<_>>().join(", "))
}
