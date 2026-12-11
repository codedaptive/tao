//! `key_line`: a key/value line of a TOML table, read by toml.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use std::ops::Range;

use toml::{Table, Value};

/// One `key = value` line.
pub(super) struct KeyLine {
    /// The key's dotted path as toml reads it: `params . "ignore"` is ["params", "ignore"].
    pub(super) path: Vec<String>,
    /// Where the value sits in the line and what it is; None when the value does not end on this line.
    pub(super) value: Option<(Range<usize>, Value)>,
}

/// `line` (with or without its ending) read as `key = value`: the key is the text before the first `=`, read by
/// toml. The value ends at the first `#` (or the line's end) before which the text parses as a value, so a `#`
/// inside a string is not taken for a comment. None when the text before the first `=` is not a key, as in a comment
/// line.
pub(super) fn key_line(line: &str) -> Option<KeyLine> {
    let line = line.trim_end_matches(['\n', '\r']);
    let eq = line.find('=')?;
    let mut table: Table = format!("{} = 0", &line[..eq]).parse().ok()?;
    let mut path = Vec::new();
    while let Some((key, value)) = table.into_iter().next() {
        path.push(key);
        match value {
            Value::Table(inner) => table = inner,
            _ => break,
        }
    }
    if path.is_empty() {
        return None;
    }
    let rest = &line[eq + 1..];
    let ends = rest.match_indices('#').map(|(at, _)| at).chain([rest.len()]);
    let value = ends.into_iter().find_map(|end| {
        let text = &rest[..end];
        let mut parsed: Table = format!("x = {text}").parse().ok()?;
        let start = eq + 1 + (text.len() - text.trim_start().len());
        Some((start..eq + 1 + text.trim_end().len(), parsed.remove("x")?))
    });
    Some(KeyLine { path, value })
}
