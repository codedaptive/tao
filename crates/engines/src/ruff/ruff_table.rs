//! `ruff_table`: the ruff settings in one settings file's text.

/// The ruff settings `text` holds. TOML that does not parse: the parser's message. A `ruff.toml` or `.ruff.toml`
/// (`pyproject` false): the whole table. A `pyproject.toml`: its `tool.ruff` table when `tool` is a table holding a
/// table `ruff` (a `[tool.ruff.lint]` table alone makes one), else None, since ruff reads such a file as holding no
/// ruff settings.
pub(crate) fn ruff_table(text: &str, pyproject: bool) -> Result<Option<toml::Table>, String> {
    let mut table: toml::Table = toml::from_str(text).map_err(|error| error.to_string())?;
    if !pyproject {
        return Ok(Some(table));
    }
    let Some(toml::Value::Table(mut tool)) = table.remove("tool") else {
        return Ok(None);
    };
    match tool.remove("ruff") {
        Some(toml::Value::Table(ruff)) => Ok(Some(ruff)),
        _ => Ok(None),
    }
}
