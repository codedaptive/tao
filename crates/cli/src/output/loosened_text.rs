//! `loosened_text`: what `cctao rules --loosened` found, as text.

use super::loosening_entry::LooseningEntry;
use super::serde_name::serde_name;
use std::fmt::Write;
use std::path::Path;

/// The rule file's path, the base revision as given, the count, then one line per entry in `list`'s order:
/// `  <kind>  <about>`, then `  before: <before>` and `  after: <after>` each only when the loosening has it, then
/// `  by <author> (<the commit's first 12 characters>)` when the entry names its commit, else `  (<why>)`. The kind
/// takes its serde name, the report's name. An entry's approval is not printed: the text names only who
/// (SPEC-baseline, "Who made it"). Every line ends in a newline.
pub fn loosened_text(file: &Path, base: &str, list: &[LooseningEntry]) -> String {
    let mut text = format!("rule file: {}\nbase: {base}\nloosened ({}):\n", file.display(), list.len());
    for entry in list {
        let l = &entry.loosening;
        // Writing to a String cannot fail.
        let _ = write!(text, "  {}  {}", serde_name(serde_json::to_value(l.kind)), l.about);
        if let Some(before) = &l.before {
            let _ = write!(text, "  before: {before}");
        }
        if let Some(after) = &l.after {
            let _ = write!(text, "  after: {after}");
        }
        match (&entry.who, &entry.why) {
            (Some(who), _) => {
                let _ = write!(text, "  by {} ({})", who.author, who.commit.chars().take(12).collect::<String>());
            }
            (None, Some(why)) => {
                let _ = write!(text, "  ({why})");
            }
            (None, None) => {}
        }
        text.push('\n');
    }
    text
}
