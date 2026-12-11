//! The report's `engines` list with each entry cut to its `engine` and `version`, so an exact assert on those two
//! keys holds when an entry carries more. A key the entry lacks stays out, so a dropped `version` never reads as
//! `null`. Anything but an array, and any entry but an object, comes back as it is, for the assert to show.

use serde_json::Value;

pub(crate) fn engine_fields(report: &Value) -> Value {
    match report["engines"].as_array() {
        Some(all) => all.iter().map(engine_and_version).collect(),
        None => report["engines"].clone(),
    }
}

/// The entry's own `engine` and `version` keys, only those it has; anything but an object as it is.
fn engine_and_version(entry: &Value) -> Value {
    match entry.as_object() {
        Some(keys) => keys
            .iter()
            .filter(|(key, _)| *key == "engine" || *key == "version")
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        None => entry.clone(),
    }
}
