// codechi:test zit
//! Tests for cut_piece_to_json.rs: the record's form of a piece.

use super::cut_piece::CutPiece;
use serde_json::json;

#[test]
fn to_json_rows() {
    let rows = vec![
        (
            CutPiece { offset: 22, bytes: "[tool.ruff]\r\na = 1\r\n".into(), after: Some("[project]".into()) },
            json!({"offset": 22, "bytes": "[tool.ruff]\r\na = 1\r\n", "after": "[project]"}),
        ),
        (
            CutPiece { offset: 0, bytes: "[tool.ruff]\n".into(), after: None },
            json!({"offset": 0, "bytes": "[tool.ruff]\n", "after": null}),
        ),
    ];
    for (piece, want) in rows {
        assert_eq!(piece.to_json(), want, "{piece:?}");
    }
}
