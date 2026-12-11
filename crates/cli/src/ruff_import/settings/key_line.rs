//! `KeyLine`: one key/value line of a TOML table, as `key_line_of` reads it. Data only; import_rule_text_tests.rs
//! covers it (through import_rule_text).

use std::ops::Range;
use toml::Value;

/// One `key = value` line.
pub(super) struct KeyLine {
    /// The key's dotted path as toml reads it: `params . "ignore"` is ["params", "ignore"].
    pub(super) path: Vec<String>,
    /// Where the value sits in the line and what it is; None when the value does not end on this line.
    pub(super) value: Option<(Range<usize>, Value)>,
}
