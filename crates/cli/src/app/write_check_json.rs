use super::char_count::char_count;
use super::json_controls::json_controls;
use crate::{saved_json, savings_from, RuleCount, Savings};
use serde_json::Value;
use std::io::{self, Write};

pub(crate) fn write_check_json(mut object: Value, counts: &[RuleCount], out: &mut dyn Write) -> io::Result<Savings> {
    let savings = savings_from(counts, char_count(&object.to_string()));
    if let Value::Object(map) = &mut object {
        map.insert("saved".to_string(), saved_json(counts, &savings));
    }
    writeln!(out, "{}", json_controls(&object.to_string()))?;
    Ok(savings)
}
