use super::SettingValue;

pub(crate) fn revive_without_rules(settings: &[(Vec<String>, SettingValue)], check: &str) -> Option<String> {
    check.split(',').find(|name| name.eq_ignore_ascii_case("revive"))?;
    let written: Vec<_> = settings.iter().filter(|(path, value)| is_revive_key(path) && !is_zero(value)).collect();
    if written.iter().any(|(path, value)| *value == SettingValue::Bool(true) && enables_rules(&path[3])) {
        return None;
    }
    written.first().map(|(path, _)| path.join("."))
}

fn is_revive_key(path: &[String]) -> bool {
    path.len() == 4
        && path.iter().zip(["linters", "settings", "revive"]).all(|(key, want)| key.eq_ignore_ascii_case(want))
}

fn enables_rules(key: &str) -> bool {
    key.eq_ignore_ascii_case("enable-default-rules") || key.eq_ignore_ascii_case("enable-all-rules")
}

fn is_zero(value: &SettingValue) -> bool {
    match value {
        SettingValue::Null => true,
        SettingValue::Bool(written) => !written,
        SettingValue::Number(written) => *written == 0.0,
        SettingValue::Text(text) => text.is_empty(),
        SettingValue::List(items) => items.is_empty(),
        SettingValue::Other => false,
    }
}
