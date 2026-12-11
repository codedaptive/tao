//! `import_record_line`: one import's line in `imports.jsonl`.

use serde_json::{Value, json};

use super::ImportRecord;

/// One JSON object, without a newline: `time`, `folder`, `kind` (`import`), `engine` (`ruff`), `rules`, `settings`,
/// `renamed` and `cut_to` (null when None), `cut` (each piece's `CutPiece::to_json`) and `written` (`{"path","hash"}`
/// per file). The keys come out sorted, as serde_json's map keeps them (its `preserve_order` is off).
pub(crate) fn import_record_line(record: &ImportRecord) -> String {
    let written: Vec<Value> =
        record.written.iter().map(|file| json!({ "path": file.path, "hash": file.hash })).collect();
    json!({
        "time": record.time,
        "folder": record.folder,
        "kind": "import",
        "engine": "ruff",
        "rules": record.rules,
        "settings": record.settings,
        "renamed": record.renamed,
        "cut_to": record.cut_to,
        "cut": record.cut.iter().map(|piece| piece.to_json()).collect::<Vec<Value>>(),
        "written": written,
    })
    .to_string()
}
