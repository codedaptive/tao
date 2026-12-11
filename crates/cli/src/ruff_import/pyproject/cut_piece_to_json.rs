//! A cut piece as the import record writes it.

use super::cut_piece::CutPiece;
use serde_json::{Value, json};

impl CutPiece {
    /// `{"offset": n, "bytes": "...", "after": "..." or null}`.
    pub(crate) fn to_json(&self) -> Value {
        json!({ "offset": self.offset, "bytes": self.bytes, "after": self.after })
    }
}
