//! `header_path`: the key path of a table header line.

use toml::{Table, Value};

/// For a header line (its first non-blank character is `[` and its trimmed text parses on its own as a TOML
/// document), the table's key path and whether it is an array of tables: `[[rule]]` is (["rule"], true),
/// `[rule.params]` is (["rule", "params"], false). None for any other line, such as `  ["a"],` inside a
/// multi-line array.
pub(super) fn header_path(line: &str) -> Option<(Vec<String>, bool)> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') {
        return None;
    }
    let mut table: Table = trimmed.parse().ok()?;
    let mut path = Vec::new();
    loop {
        let (key, value) = table.into_iter().next()?;
        path.push(key);
        match value {
            Value::Table(inner) if inner.is_empty() => return Some((path, false)),
            Value::Table(inner) => table = inner,
            Value::Array(_) => return Some((path, true)),
            _ => return None,
        }
    }
}
