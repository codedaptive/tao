use super::{is_python_identifier, ResolveEntry};
use crate::failed::failed;
use crate::types::Stop;
use serde_json::Value;

pub(crate) fn resolve_entries(config: &str, text: Option<&str>) -> Result<Vec<Result<ResolveEntry, String>>, Stop> {
    let absent = || Stop::NoFiles { why: format!("{config} declares no resolve entries") };
    let doc: Value = serde_json::from_str(text.ok_or_else(absent)?)
        .map_err(|err| failed(format!("resolve config {config} is not JSON: {err}")))?;
    let object = doc.as_object().ok_or_else(|| failed(format!("resolve config {config} is not a JSON object")))?;
    let entries = object.get("resolve").ok_or_else(absent)?.as_array()
        .ok_or_else(|| failed(format!("resolve config {config}: resolve is not a list")))?;
    if entries.is_empty() {
        return Err(absent());
    }
    Ok(entries.iter().enumerate().map(|(i, value)| read_entry(i + 1, value)).collect())
}

fn read_entry(number: usize, value: &Value) -> Result<ResolveEntry, String> {
    let skipped = |why: &str| format!("resolve entry {number}: {why}; Ting skips it");
    let language = match value.get("language") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => "(none)".into(),
    };
    if language != "python" {
        return Err(skipped(&format!("language {language} is not python")));
    }
    let call = value["call"].as_str()
        .filter(|s| s.strip_suffix(".<name>").is_some_and(is_python_identifier))
        .ok_or_else(|| skipped("call is not <word>.<name>"))?;
    let bad_to = || skipped("to is not a list of globs holding <name>");
    let globs = value["to"].as_array().filter(|items| !items.is_empty()).ok_or_else(bad_to)?;
    let mut to = Vec::new();
    for glob in globs {
        let text = glob.as_str().filter(|s| s.matches("<name>").count() == 1).ok_or_else(bad_to)?;
        to.push(text.to_owned());
    }
    Ok(ResolveEntry { number, call: call.to_owned(), to })
}
