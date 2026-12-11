//! `parse_user_config`: the user's config read from the text of `~/.config/cctao/config.toml`.

use super::UserConfig;

/// The keys `savings_line` and `state`, each a bool: `savings_line` None when absent, `state` true when absent.
/// `Err(why)` when the text is not TOML (the first line of the parser's message), when any other key is present
/// (``unknown key `<key>` ``, the first in sorted order, escaped as Rust's `escape_debug` does), or when
/// `savings_line` or `state` is not a bool. `why` is always one line: it never holds a newline.
pub(crate) fn parse_user_config(text: &str) -> Result<UserConfig, String> {
    // The parser's message spans several lines (a source snippet); the caller prints `why` on one stderr line.
    let table = text
        .parse::<toml::Table>()
        .map_err(|error| error.to_string().lines().next().unwrap_or_default().to_string())?;
    // `min` rather than the first key: the table's iteration order depends on toml's `preserve_order` feature.
    if let Some(key) = table.keys().filter(|key| *key != "savings_line" && *key != "state").min() {
        // A quoted TOML key may hold a newline (`"a\nb"`); escaping keeps `why` on one line.
        return Err(format!("unknown key `{}`", key.escape_debug()));
    }
    Ok(UserConfig { savings_line: switch(&table, "savings_line")?, state: switch(&table, "state")?.unwrap_or(true) })
}

/// The bool at `key`, None when absent; ``<key> must be true or false`` when it is not a bool.
fn switch(table: &toml::Table, key: &str) -> Result<Option<bool>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::Boolean(on)) => Ok(Some(*on)),
        Some(_) => Err(format!("{key} must be true or false")),
    }
}
