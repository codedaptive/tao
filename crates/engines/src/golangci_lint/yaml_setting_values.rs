use super::SettingValue;
use crate::yaml::{core_value, YamlEntry, YamlValue};
use saphyr_parser::ScalarStyle;

pub(crate) fn yaml_setting_values(entries: &[YamlEntry]) -> Vec<(Vec<String>, SettingValue)> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| !entry.item)
        .map(|(index, entry)| {
            let value = match &entry.value {
                YamlValue::Null => SettingValue::Null,
                YamlValue::Plain(text) => plain(text),
                YamlValue::Quoted(text) => SettingValue::Text(text.clone()),
                YamlValue::Nested => nested(&entry.path, &entries[index + 1..]),
            };
            (entry.path.clone(), value)
        })
        .collect()
}

fn plain(text: &str) -> SettingValue {
    let read = core_value(text, ScalarStyle::Plain, None).unwrap_or_default();
    match read.split_once(' ') {
        Some(("bool", written)) => SettingValue::Bool(written == "true"),
        Some(("number", written)) => written.parse().map_or(SettingValue::Other, SettingValue::Number),
        _ => SettingValue::Text(text.to_string()),
    }
}

fn nested(path: &[String], after: &[YamlEntry]) -> SettingValue {
    let mut under = after.iter().take_while(|entry| entry.path.starts_with(path)).peekable();
    if under.peek().is_some_and(|first| !first.item) {
        return SettingValue::Other;
    }
    let items = under.filter(|entry| entry.item && entry.path == path);
    SettingValue::List(
        items
            .map(|entry| match &entry.value {
                YamlValue::Null => Some(String::new()),
                YamlValue::Plain(text) | YamlValue::Quoted(text) => Some(text.clone()),
                YamlValue::Nested => None,
            })
            .collect(),
    )
}
