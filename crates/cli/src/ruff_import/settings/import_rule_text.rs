//! `import_rule_text`: the rule file's text with an import's rules, params and `config` written in.

use super::append_block::append_block;
use super::apply_gain::apply_gain;
use super::import_rules::ImportRules;
use super::new_rule_lines::new_rule_lines;
use super::rule_file_edit::RuleFileEdit;

/// `text` edited by exact lines (SPEC-engine-settings, 2): each new rule appended at the end after a blank line,
/// then each gain written into its rule's table or its override. Every byte not edited is kept, comments included;
/// lines written end in CRLF when `text` holds one, else LF. Err when a gain cannot be written, or when the result
/// does not parse as TOML (naming the parser's first line).
pub(crate) fn import_rule_text(text: &str, rules: &ImportRules) -> Result<RuleFileEdit, String> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let mut added = Vec::new();
    for rule in &rules.new_rules {
        let block = new_rule_lines(rule);
        added.push((format!("rule {}", rule.id), block.join("\n")));
        append_block(&mut lines, &block, eol);
    }
    for gain in &rules.gains {
        apply_gain(&mut lines, gain, eol, &mut added)?;
    }
    let text = lines.concat();
    if let Err(e) = text.parse::<toml::Table>() {
        let first = e.to_string().lines().next().unwrap_or_default().to_string();
        return Err(format!("the edited rule file does not parse: {first}"));
    }
    Ok(RuleFileEdit { text, added })
}
