use super::SettingValue;

const CHARACTERS: [&str; 9] = [
    "left-to-right-embedding",
    "right-to-left-embedding",
    "pop-directional-formatting",
    "left-to-right-override",
    "right-to-left-override",
    "left-to-right-isolate",
    "right-to-left-isolate",
    "first-strong-isolate",
    "pop-directional-isolate",
];

pub(crate) fn bidichk_subset(settings: &[(Vec<String>, SettingValue)], check: &str) -> Option<String> {
    check.split(',').find(|name| name.eq_ignore_ascii_case("bidichk"))?;
    let written: Vec<_> =
        settings.iter().filter(|(path, _)| is_character(path)).map(|(path, value)| (path, switched_on(value))).collect();
    if let Some((path, _)) = written.iter().find(|(_, on)| on.is_none()) {
        return Some(path.join("."));
    }
    let on: Vec<_> = written.iter().filter(|(_, on)| *on == Some(true)).map(|(path, _)| path).collect();
    if CHARACTERS.iter().all(|character| on.iter().any(|path| path[3].eq_ignore_ascii_case(character))) {
        return None;
    }
    on.first().map(|path| path.join("."))
}

fn is_character(path: &[String]) -> bool {
    path.len() == 4
        && path.iter().zip(["linters", "settings", "bidichk"]).all(|(key, want)| key.eq_ignore_ascii_case(want))
        && CHARACTERS.iter().any(|character| path[3].eq_ignore_ascii_case(character))
}

fn switched_on(value: &SettingValue) -> Option<bool> {
    match value {
        SettingValue::Bool(written) => Some(*written),
        SettingValue::Null => Some(false),
        SettingValue::Text(text) if text.is_empty() => Some(false),
        _ => None,
    }
}
