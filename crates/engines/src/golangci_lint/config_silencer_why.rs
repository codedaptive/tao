use super::{
    bidichk_subset, json_setting, revive_without_rules, silences, yaml_setting_values, SettingValue, LINTER_SILENCER_KEYS,
};
use crate::yaml::yaml_entries;
use serde_json::Value;

pub(crate) fn config_silencer_why(name: &str, text: &str, check: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    let settings = match name.rsplit_once('.').map(|(_, ext)| ext) {
        Some("json") => serde_json::from_str::<Value>(text).map(|root| json_settings(&root, &[])).map_err(|_| "JSON"),
        Some("toml") => toml::from_str::<Value>(text).map(|root| json_settings(&root, &[])).map_err(|_| "TOML"),
        _ => yaml_entries(text).map(|entries| yaml_setting_values(&entries)).map_err(|_| "YAML"),
    };
    match settings {
        Ok(settings) => settings
            .iter()
            .find_map(|(path, value)| silencer(path, value, check))
            .map(|key| {
                format!(
                    "golangci-lint config `{name}` sets `{key}`, which leaves out findings or files; the rule file is \
                     the only home for an exception, so cctao reads no findings under it"
                )
            })
            .or_else(|| {
                revive_without_rules(&settings, check).map(|key| {
                    format!(
                        "golangci-lint config `{name}` sets `{key}` without `enable-default-rules: true` or \
                         `enable-all-rules: true`, so revive runs none of its rules; the rule file is the only home \
                         for an exception, so cctao reads no findings under it"
                    )
                })
            })
            .or_else(|| {
                bidichk_subset(&settings, check).map(|key| {
                    format!(
                        "golangci-lint config `{name}` sets `{key}` without all nine of bidichk's characters set true, \
                         so bidichk checks only the characters set true; the rule file is the only home for an \
                         exception, so cctao reads no findings under it"
                    )
                })
            }),
        Err(kind) => Some(format!(
            "golangci-lint config `{name}` does not parse as {kind}, so cctao cannot tell whether it leaves out findings \
             or files and reads no findings under it"
        )),
    }
}

fn json_settings(value: &Value, path: &[String]) -> Vec<(Vec<String>, SettingValue)> {
    match value {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, child)| {
                let path = [path, &[key.clone()]].concat();
                let under = json_settings(child, &path);
                std::iter::once((path, json_setting(child))).chain(under)
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(|item| json_settings(item, path)).collect(),
        _ => Vec::new(),
    }
}

fn silencer(path: &[String], value: &SettingValue, check: &str) -> Option<String> {
    match path {
        [root, section, linter, rest @ ..]
            if root.eq_ignore_ascii_case("linters") && section.eq_ignore_ascii_case("settings") =>
        {
            check.split(',').find(|name| name.eq_ignore_ascii_case(linter))?;
            let (_, keys) = LINTER_SILENCER_KEYS.iter().find(|(name, _)| name.eq_ignore_ascii_case(linter))?;
            keys.iter().find_map(|(pattern, when)| {
                let mut actual = rest.iter();
                for segment in pattern.split('.') {
                    let key = actual.next()?;
                    if segment != "*" && !segment.eq_ignore_ascii_case(key) {
                        return None;
                    }
                }
                let refused = actual.len() > 0 || silences(*when, value);
                refused.then(|| path[..path.len() - actual.len()].join("."))
            })
        }
        _ => global_silencer(path),
    }
}

fn global_silencer(path: &[String]) -> Option<String> {
    for (index, key) in path.iter().enumerate() {
        if key.eq_ignore_ascii_case("exclusions") || key.eq_ignore_ascii_case("exclude-rules") {
            return Some(path[..=index].join("."));
        }
        if index == 1 {
            let prefix = match path[0].as_str() {
                root if root.eq_ignore_ascii_case("issues") => "exclude",
                root if root.eq_ignore_ascii_case("run") => "skip-",
                _ => continue,
            };
            if key.get(..prefix.len()).is_some_and(|start| start.eq_ignore_ascii_case(prefix)) {
                return Some(path[..=index].join("."));
            }
        }
    }
    None
}
