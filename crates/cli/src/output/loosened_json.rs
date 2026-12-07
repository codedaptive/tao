//! `loosened_json`: what `cctao rules --loosened` found, as one JSON object.

use super::loosening_entry::LooseningEntry;
use serde_json::{json, Value};
use std::path::Path;

/// `{"rule_file", "base", "loosened", "count"}`: the rule file's path, the base revision as given, each entry in
/// `list`'s order, and how many there are. An entry is its loosening's `{"kind", "about", "before", "after"}` (the
/// kind by its serde name; `before` and `after` present only when the loosening has them), then `who`, as
/// `{"commit", "author"}` or null, then `why` only when the entry has one and `approval` only when it has one.
pub fn loosened_json(file: &Path, base: &str, list: &[LooseningEntry]) -> Value {
    json!({
        "rule_file": file.display().to_string(),
        "base": base,
        "loosened": list.iter().map(entry_json).collect::<Vec<_>>(),
        "count": list.len(),
    })
}

/// One entry's object.
fn entry_json(entry: &LooseningEntry) -> Value {
    // A Loosening always serializes, as an object: its fields are an enum of unit variants, a string and options.
    let mut value = serde_json::to_value(&entry.loosening).unwrap_or_default();
    if let Value::Object(object) = &mut value {
        let who = entry.who.as_ref().map_or(Value::Null, |who| json!({"commit": who.commit, "author": who.author}));
        object.insert("who".to_string(), who);
        if let Some(why) = &entry.why {
            object.insert("why".to_string(), json!(why));
        }
        if let Some(approval) = &entry.approval {
            object.insert("approval".to_string(), json!(approval));
        }
    }
    value
}
