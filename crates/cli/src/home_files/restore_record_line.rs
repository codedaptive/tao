//! `restore_record_line`: the line in `imports.jsonl` that closes one import.

use serde_json::json;

/// One JSON object, without a newline: `time` (the restore's), `folder` (the repository's top), `kind` (`restore`)
/// and `import` (the `time` of the import it closes). The keys come out sorted, as serde_json's map keeps them.
pub(crate) fn restore_record_line(time: &str, folder: &str, import_time: &str) -> String {
    json!({ "time": time, "folder": folder, "kind": "restore", "import": import_time }).to_string()
}
