//! A cut piece read back from the import record.

use super::cut_piece::CutPiece;
use serde_json::Value;

impl CutPiece {
    /// The piece `to_json` wrote; None when `value` is not an object with an unsigned `offset`, a string `bytes`
    /// and an `after` that is a string or null.
    pub(crate) fn from_json(value: &Value) -> Option<CutPiece> {
        let offset = usize::try_from(value.get("offset")?.as_u64()?).ok()?;
        let bytes = value.get("bytes")?.as_str()?.to_string();
        let after = match value.get("after")? {
            Value::Null => None,
            Value::String(after) => Some(after.clone()),
            _ => return None,
        };
        Some(CutPiece { offset, bytes, after })
    }
}
