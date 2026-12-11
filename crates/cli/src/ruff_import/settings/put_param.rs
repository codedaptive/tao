//! `put_param`: one param of a rule or override set in the rule file's lines.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use toml::Value;

use super::super::header_path::header_path;
use super::key_line_of::key_line_of;
use super::next_header::next_header;

/// Sets the param `key` of the `[[<kind>]]` table whose header is at `start`, naming it `what` in an error.
/// `value_text` gives the value's new text from its current value (None when it has none). A one-line
/// `params.<key> = ...` in the table, or `<key> = ...` in a `[<kind>.params]` table right after it, has its value
/// replaced, keeping the key as written and any comment after it. Otherwise the line is inserted after the last line
/// that is neither blank nor a comment, of the `[<kind>.params]` table when there is one, else of the table. Err when
/// the table gives `params` inline, or the value spans lines. Returns the line set, without its ending.
pub(super) fn put_param(
    lines: &mut Vec<String>,
    (start, kind, what): (usize, &str, &str),
    key: &str,
    value_text: impl Fn(Option<&Value>) -> Result<String, String>,
    eol: &str,
) -> Result<String, String> {
    let refuse = || {
        format!(
            "{what} gives its params inline or across lines; move the params to params.{key} = ... lines, then \
             import again."
        )
    };
    let end = next_header(lines, start);
    let params_table = (vec![kind.to_string(), "params".to_string()], false);
    let has_sub = lines.get(end).and_then(|line| header_path(line)) == Some(params_table);
    let mut spans = vec![(start + 1..end, vec!["params", key])];
    if has_sub {
        spans.push((end + 1..next_header(lines, end), vec![key]));
    }
    for (span, want) in &spans {
        for i in span.clone() {
            let Some(line) = key_line_of(&lines[i]) else { continue };
            if line.path == ["params"] {
                return Err(refuse());
            }
            if line.path != *want {
                continue;
            }
            let Some((range, old)) = line.value else { return Err(refuse()) };
            let text = value_text(Some(&old))?;
            lines[i].replace_range(range, &text);
            return Ok(lines[i].trim_end_matches(['\n', '\r']).to_string());
        }
    }
    let (span, _) = &spans[spans.len() - 1];
    let content = |i: &usize| !lines[*i].trim().is_empty() && !lines[*i].trim().starts_with('#');
    let at = span.clone().rev().find(content).unwrap_or(span.start - 1);
    let added = format!("{}{key} = {}", if has_sub { "" } else { "params." }, value_text(None)?);
    if !lines[at].ends_with('\n') {
        lines[at].push_str(eol);
    }
    lines.insert(at + 1, format!("{added}{eol}"));
    Ok(added)
}
