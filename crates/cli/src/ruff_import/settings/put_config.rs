//! `put_config`: a `config` line inserted into a `[[rule]]` table of the rule file's lines.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use super::next_header::next_header;
use super::toml_string::toml_string;

/// Inserts `config = "<config>"` into the `[[rule]]` table whose header is at `start`, after the table's last line
/// that is neither blank nor a comment: so in the table itself, never in a `[rule.params]` table after it. The line
/// it follows gains `eol` first when it has no ending. Returns the line inserted, without its ending.
pub(super) fn put_config(lines: &mut Vec<String>, start: usize, config: &str, eol: &str) -> String {
    let content = |i: &usize| !lines[*i].trim().is_empty() && !lines[*i].trim().starts_with('#');
    let at = (start + 1..next_header(lines, start)).rev().find(content).unwrap_or(start);
    let line = format!("config = {}", toml_string(config));
    if !lines[at].ends_with('\n') {
        lines[at].push_str(eol);
    }
    lines.insert(at + 1, format!("{line}{eol}"));
    line
}
