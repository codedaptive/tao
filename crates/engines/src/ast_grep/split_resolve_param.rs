use serde::Serialize;
use serde_json::Value;

pub(crate) fn split_resolve_param<P: Serialize>(params: &P, check: &str) -> Result<Option<String>, String> {
    let Ok(Value::Object(map)) = serde_json::to_value(params) else { return Ok(None) };
    let Some(value) = map.get("resolve") else { return Ok(None) };
    let Some(config) = value.as_str() else {
        return Err(format!("param resolve in {check}: not a string naming Ting's config"));
    };
    if let Some(key) = map.keys().find(|key| *key != "resolve") {
        return Err(format!("param {key} in {check}: resolve takes no other param"));
    }
    Ok(Some(config.to_owned()))
}
