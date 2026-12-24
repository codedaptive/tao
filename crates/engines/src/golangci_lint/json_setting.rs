use super::SettingValue;
use serde_json::Value;

pub(crate) fn json_setting(value: &Value) -> SettingValue {
    match value {
        Value::Null => SettingValue::Null,
        Value::Bool(written) => SettingValue::Bool(*written),
        Value::Number(written) => written.as_f64().map_or(SettingValue::Other, SettingValue::Number),
        Value::String(text) => SettingValue::Text(text.clone()),
        Value::Array(items) => SettingValue::List(items.iter().map(item).collect()),
        Value::Object(map) if map.is_empty() => SettingValue::List(Vec::new()),
        Value::Object(_) => SettingValue::Other,
    }
}

fn item(value: &Value) -> Option<String> {
    match value {
        Value::Null => Some(String::new()),
        Value::Bool(written) => Some(written.to_string()),
        Value::Number(written) => Some(written.to_string()),
        Value::String(text) => Some(text.clone()),
        Value::Array(_) | Value::Object(_) => None,
    }
}
