use super::{SettingValue, SilencerWhen};

pub(crate) fn silences(when: SilencerWhen, value: &SettingValue) -> bool {
    match when {
        _ if *value == SettingValue::Null => false,
        SilencerWhen::Bool(silent) => boolean(value).is_none_or(|written| written == silent),
        SilencerWhen::Above(level) => !matches!(value, SettingValue::Number(written) if *written <= level),
        SilencerWhen::Below(level) => !matches!(value, SettingValue::Number(written) if *written >= level),
        SilencerWhen::Limit(level) => {
            !matches!(value, SettingValue::Number(written) if (0.0..=level).contains(written))
        }
        SilencerWhen::Values(silent) => {
            scalar(value).is_none_or(|written| silent.iter().any(|one| one.eq_ignore_ascii_case(&written)))
        }
        SilencerWhen::Only(kept) => scalar(value).is_none_or(|written| !kept.contains(&written.as_str())),
        SilencerWhen::Extra(default) => {
            items(value).is_none_or(|written| written.iter().any(|item| !default.contains(&item.as_str())))
        }
        SilencerWhen::Missing(default) => {
            items(value).is_none_or(|written| !written.is_empty() && default.iter().any(|item| lacks(&written, item)))
        }
        SilencerWhen::Exact(default) => {
            silences(SilencerWhen::Extra(default), value) || silences(SilencerWhen::Missing(default), value)
        }
        SilencerWhen::Checks(default) => items(value).is_none_or(|written| {
            written.is_empty()
                || (default.contains(&"all") && lacks(&written, "all"))
                || written.iter().any(|item| item.starts_with('-') && !default.contains(&item.as_str()))
        }),
    }
}

fn boolean(value: &SettingValue) -> Option<bool> {
    match value {
        SettingValue::Bool(written) => Some(*written),
        SettingValue::Text(text) if text.is_empty() => Some(false),
        _ => None,
    }
}

fn lacks(written: &[String], item: &str) -> bool {
    written.iter().all(|one| one != item)
}

fn items(value: &SettingValue) -> Option<Vec<String>> {
    match value {
        SettingValue::List(items) => items.iter().cloned().collect(),
        SettingValue::Text(text) if text.is_empty() => Some(Vec::new()),
        _ => scalar(value).map(|text| vec![text]),
    }
}

fn scalar(value: &SettingValue) -> Option<String> {
    match value {
        SettingValue::Bool(written) => Some(written.to_string()),
        SettingValue::Number(written) => Some(written.to_string()),
        SettingValue::Text(text) => Some(text.clone()),
        SettingValue::Null | SettingValue::List(_) | SettingValue::Other => None,
    }
}
