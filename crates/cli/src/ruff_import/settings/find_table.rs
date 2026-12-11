//! `find_table`: the array-of-tables entry a key names.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use toml::Value;

use super::super::header_path::header_path;
use super::key_line_of::key_line_of;
use super::next_header::next_header;

/// The index of the header line of the first `[[<kind>]]` whose span has `<key> = "<id>"` (read by toml), such as
/// the `[[rule]]` whose `id` is "ruff-e"; None when there is none.
pub(super) fn find_table(lines: &[String], kind: &str, key: &str, id: &str) -> Option<usize> {
    (0..lines.len()).find(|&start| {
        header_path(&lines[start]) == Some((vec![kind.to_string()], true))
            && lines[start + 1..next_header(lines, start)].iter().filter_map(|line| key_line_of(line)).any(|line| {
                line.path == [key] && matches!(line.value, Some((_, Value::String(ref s))) if s == id)
            })
    })
}
