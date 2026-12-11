//! `stripped_text`: one ruff settings file's text with its silencer keys removed, as a `ruff.toml` text.

use crate::ruff::ruff_table;
use std::path::Path;

/// The keys that silence a code, removed at the top level and inside a `lint` table.
const SILENCER_KEYS: [&str; 4] = ["ignore", "extend-ignore", "per-file-ignores", "extend-per-file-ignores"];

/// The ruff settings of `text` (a `pyproject.toml` when `pyproject`, giving its `tool.ruff` table with no prefix,
/// proof y2; nothing there is an empty table) with every silencer key removed and every other key kept with its value
/// (SPEC-engine-settings: only silencer keys are removed). Values are kept, not formatting or comments: only ruff
/// reads the copy. `extend`: Some sets the top-level `extend` to that path, the extended file's copy, which must be
/// absolute since ruff reads a relative one from the copy's folder (proof e3, e4); None removes `extend`. TOML that
/// does not parse, or a table that does not print: its message.
pub(crate) fn stripped_text(text: &str, pyproject: bool, extend: Option<&Path>) -> Result<String, String> {
    let mut table = ruff_table(text, pyproject)?.unwrap_or_default();
    strip(&mut table);
    if let Some(toml::Value::Table(lint)) = table.get_mut("lint") {
        strip(lint);
    }
    match extend {
        Some(path) => table.insert("extend".to_string(), path.to_string_lossy().into_owned().into()),
        None => table.remove("extend"),
    };
    toml::to_string(&table).map_err(|error| error.to_string())
}

/// Removes the silencer keys from one table.
fn strip(table: &mut toml::Table) {
    for key in SILENCER_KEYS {
        table.remove(key);
    }
}
