use super::UserConfig;
use rules::HomeSetting;

pub(crate) fn parse_user_config(text: &str) -> Result<UserConfig, String> {
    let table = text
        .parse::<toml::Table>()
        .map_err(|error| error.to_string().lines().next().unwrap_or_default().to_string())?;
    let known = ["savings_line", "state", "refusal_overrides"];
    if let Some(key) = table.keys().filter(|key| !known.contains(&key.as_str())).min() {
        return Err(format!("unknown key `{}`", key.escape_debug()));
    }
    let mut config = UserConfig {
        savings_line: switch(&table, "savings_line")?,
        state: switch(&table, "state")?.unwrap_or(true),
        ..UserConfig::default()
    };
    if let Some(value) = table.get("refusal_overrides") {
        config.overrides_table = true;
        match value.as_table() {
            Some(settings) => read_settings(settings, &mut config),
            None => config.override_problems.push("[refusal_overrides]: must be a table".into()),
        }
    }
    Ok(config)
}

fn read_settings(table: &toml::Table, config: &mut UserConfig) {
    let mut entries: Vec<_> = table.iter().collect();
    entries.sort_unstable_by_key(|(key, _)| *key);
    for (key, value) in entries {
        let problem = match (HomeSetting::from_name(key), value.as_bool()) {
            (Some(setting), Some(true)) => {
                config.overrides.set(setting);
                continue;
            }
            (Some(_), Some(false)) => continue,
            (Some(_), None) => "must be true",
            (None, _) => "not a setting of the user's config",
        };
        config.override_problems.push(format!("[refusal_overrides] {}: {problem}", key.escape_debug()));
    }
}

fn switch(table: &toml::Table, key: &str) -> Result<Option<bool>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::Boolean(on)) => Ok(Some(*on)),
        Some(_) => Err(format!("{key} must be true or false")),
    }
}
