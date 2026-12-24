use super::loosening_entry::LooseningEntry;
use serde_json::{json, Value};
use std::path::Path;

pub fn loosened_json(file: &Path, base: &str, list: &[LooseningEntry]) -> Value {
    json!({
        "rule_file": file.display().to_string(),
        "base": base,
        "loosened": list.iter().map(entry_json).collect::<Vec<_>>(),
        "count": list.len(),
    })
}

fn entry_json(entry: &LooseningEntry) -> Value {
    let mut value = serde_json::to_value(&entry.loosening)
        .expect("a Loosening contains only unit variants, strings and optional strings");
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
