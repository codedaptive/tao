use toml::{Table, Value};

pub(crate) fn ruff_table_or_unreadable(bytes: &[u8]) -> bool {
    let Some(table) = std::str::from_utf8(bytes).ok().and_then(|text| text.parse::<Table>().ok()) else {
        return true;
    };
    matches!(table.get("tool").and_then(|tool| tool.get("ruff")), Some(Value::Table(_)))
}
