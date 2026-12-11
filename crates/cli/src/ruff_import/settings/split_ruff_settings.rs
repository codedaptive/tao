//! `split_ruff_settings`: the project's ruff settings split into selectors, silencers and the rest.

use toml::{Table, Value};

use super::push_new::push_new;
use super::ruff_settings_parts::RuffSettingsParts;
use super::string_list::string_list;

/// The keys that turn a code on (SPEC-engine-settings, The project's ruff settings).
const SELECTORS: [&str; 2] = ["select", "extend-select"];
/// The silencer keys that hold a list of codes.
const IGNORES: [&str; 2] = ["ignore", "extend-ignore"];
/// The silencer keys that hold a table of glob to codes.
const PER_FILE: [&str; 2] = ["per-file-ignores", "extend-per-file-ignores"];

/// `settings` split into its parts: `settings` is ruff's settings as ruff.toml holds them (for pyproject.toml, the
/// `tool.ruff` table). The top-level keys are read before those under `lint`. Err names the dotted key whose value is
/// not a list of strings, or for a per-file key not a table of lists of strings.
pub(crate) fn split_ruff_settings(settings: &Table) -> Result<RuffSettingsParts, String> {
    let mut parts = RuffSettingsParts::default();
    take_from(settings, "", &mut parts)?;
    for (key, value) in settings {
        if is_selector_or_silencer(key) {
            continue;
        }
        let Value::Table(lint) = value else {
            parts.others.insert(key.clone(), value.clone());
            continue;
        };
        if key != "lint" {
            parts.others.insert(key.clone(), value.clone());
            continue;
        }
        take_from(lint, "lint.", &mut parts)?;
        let rest: Table =
            lint.iter().filter(|(k, _)| !is_selector_or_silencer(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
        if !rest.is_empty() {
            parts.others.insert(key.clone(), Value::Table(rest));
        }
    }
    Ok(parts)
}

fn is_selector_or_silencer(key: &str) -> bool {
    SELECTORS.contains(&key) || IGNORES.contains(&key) || PER_FILE.contains(&key)
}

/// Adds `table`'s selectors and silencers to `parts`; `prefix` is how an error names the table ("" or "lint.").
fn take_from(table: &Table, prefix: &str, parts: &mut RuffSettingsParts) -> Result<(), String> {
    let codes = |key: &str| -> Result<Vec<String>, String> {
        let wrong = || format!("{prefix}{key} is not a list of strings");
        table.get(key).map_or(Ok(Vec::new()), |value| string_list(value).ok_or_else(wrong))
    };
    for key in SELECTORS {
        push_new(&mut parts.selectors, codes(key)?);
    }
    for key in IGNORES {
        push_new(&mut parts.ignore, codes(key)?);
    }
    for key in PER_FILE {
        let Some(value) = table.get(key) else { continue };
        let wrong = || format!("{prefix}{key} is not a table of lists of strings");
        for (glob, list) in value.as_table().ok_or_else(wrong)? {
            push_new(parts.per_file_ignores.entry(glob.clone()).or_default(), string_list(list).ok_or_else(wrong)?);
        }
    }
    Ok(())
}
