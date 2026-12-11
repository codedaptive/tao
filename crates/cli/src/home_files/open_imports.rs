//! `open_imports`: the imports in `imports.jsonl` that no restore has closed.

use serde_json::Value;

use super::{ImportRecord, WrittenFile};
use crate::ruff_import::pyproject::CutPiece;

/// The import lines of `text` (the whole of `imports.jsonl`) that no later restore line closes, newest first (the
/// reverse of file order), so a restore and uninstall put the latest import of a folder back before an earlier one. A
/// restore line closes each earlier import with its `folder` whose `time` is the restore's `import`. A line that is not
/// JSON, has another `kind`, or lacks a field of its kind or has it with the wrong type, is skipped.
pub(crate) fn open_imports(text: &str) -> Vec<ImportRecord> {
    let mut open: Vec<ImportRecord> = Vec::new();
    for value in text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
        match value.get("kind").and_then(Value::as_str) {
            Some("import") => open.extend(import_record(&value)),
            Some("restore") => {
                if let Some((folder, import)) = restore(&value) {
                    open.retain(|record| record.folder != folder || record.time != import);
                }
            }
            _ => {}
        }
    }
    open.reverse();
    open
}

/// The import an `import` line records; None when a field is missing or has the wrong type, or `engine` is not ruff.
fn import_record(value: &Value) -> Option<ImportRecord> {
    if value.get("engine")?.as_str()? != "ruff" {
        return None;
    }
    let cut = value.get("cut")?.as_array()?.iter().map(CutPiece::from_json).collect::<Option<Vec<_>>>()?;
    let written = value.get("written")?.as_array()?.iter().map(written_file).collect::<Option<Vec<_>>>()?;
    Some(ImportRecord {
        time: text(value, "time")?,
        folder: text(value, "folder")?,
        rules: text(value, "rules")?,
        settings: text(value, "settings")?,
        renamed: text_or_null(value, "renamed")?,
        cut_to: text_or_null(value, "cut_to")?,
        cut,
        written,
    })
}

/// The `folder` and `import` of a `restore` line, which also has its own `time`.
fn restore(value: &Value) -> Option<(String, String)> {
    text(value, "time")?;
    Some((text(value, "folder")?, text(value, "import")?))
}

fn written_file(value: &Value) -> Option<WrittenFile> {
    Some(WrittenFile { path: text(value, "path")?, hash: text(value, "hash")? })
}

fn text(value: &Value, key: &str) -> Option<String> {
    Some(value.get(key)?.as_str()?.to_string())
}

/// Some(None) for null, Some(Some(text)) for a string, None for a missing key or another type.
fn text_or_null(value: &Value, key: &str) -> Option<Option<String>> {
    match value.get(key)? {
        Value::Null => Some(None),
        Value::String(text) => Some(Some(text.clone())),
        _ => None,
    }
}
