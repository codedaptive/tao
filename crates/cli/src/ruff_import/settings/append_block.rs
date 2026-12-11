//! `append_block`: a table appended at the end of the rule file's lines.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

/// Appends `block` to `lines` (each line with its ending, as `split_inclusive` gives them), after a blank line when
/// `lines` holds any. The last line gains `eol` first when it has no ending.
pub(super) fn append_block(lines: &mut Vec<String>, block: &[String], eol: &str) {
    if let Some(last) = lines.last_mut() {
        if !last.ends_with('\n') {
            last.push_str(eol);
        }
        lines.push(eol.to_string());
    }
    lines.extend(block.iter().map(|line| format!("{line}{eol}")));
}
