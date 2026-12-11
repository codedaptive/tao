//! The report's `engines` list with each entry cut to its `engine` and `version`, so an exact assert on those two
//! keys holds when an entry carries more. Anything but an array comes back as it is, for the assert to show.

use serde_json::{json, Value};

pub(crate) fn engine_fields(report: &Value) -> Value {
    match report["engines"].as_array() {
        Some(all) => all.iter().map(|e| json!({ "engine": e["engine"], "version": e["version"] })).collect(),
        None => report["engines"].clone(),
    }
}
