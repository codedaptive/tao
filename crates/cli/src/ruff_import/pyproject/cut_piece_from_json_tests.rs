// codechi:test zut

use super::cut_piece::CutPiece;
use serde_json::json;

#[test]
fn from_json_rows() {
    let piece = |offset, after: Option<&str>| CutPiece { offset, bytes: "[tool.ruff]\n".into(), after: after.map(Into::into) };
    let rows = vec![
        (json!({"offset": 7, "bytes": "[tool.ruff]\n", "after": "[a]"}), Some(piece(7, Some("[a]")))),
        (json!({"offset": 0, "bytes": "[tool.ruff]\n", "after": null}), Some(piece(0, None))),
        (json!({"bytes": "[tool.ruff]\n", "after": null}), None),
        (json!({"offset": 0, "after": null}), None),
        (json!({"offset": 0, "bytes": "[tool.ruff]\n"}), None),
        (json!({"offset": -1, "bytes": "[tool.ruff]\n", "after": null}), None),
        (json!({"offset": 0, "bytes": 3, "after": null}), None),
        (json!({"offset": 0, "bytes": "[tool.ruff]\n", "after": 1}), None),
        (json!("[tool.ruff]"), None),
    ];
    for (value, want) in rows {
        assert_eq!(CutPiece::from_json(&value), want, "{value}");
    }
}
