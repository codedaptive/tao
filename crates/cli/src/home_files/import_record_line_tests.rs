// codechi:test zit
//! Tests for import_record_line: the exact line for an import that renamed a file and one that cut pyproject tables.

use super::{ImportRecord, WrittenFile, import_record_line};
use crate::ruff_import::pyproject::CutPiece;

#[test]
fn import_record_line_is_the_exact_json_line() {
    let renamed = ImportRecord {
        time: "2026-12-10T08:00:00Z".to_string(),
        folder: "/work/repo".to_string(),
        rules: "/work/repo/tao.toml".to_string(),
        settings: "/work/repo/ruff.toml".to_string(),
        renamed: Some("/work/repo/ruff.toml.old".to_string()),
        cut_to: None,
        cut: vec![],
        written: vec![WrittenFile { path: "/work/repo/tao-ruff.toml".to_string(), hash: "abc123".to_string() }],
    };
    let cut = ImportRecord {
        time: "2026-12-10T09:30:05Z".to_string(),
        folder: "/work/py".to_string(),
        rules: "/work/py/tao.toml".to_string(),
        settings: "/work/py/pyproject.toml".to_string(),
        renamed: None,
        cut_to: Some("/work/py/pyproject.toml.ruff.old".to_string()),
        cut: vec![
            CutPiece { offset: 12, bytes: "[tool.ruff]\nline-length = 100\n".to_string(), after: None },
            CutPiece { offset: 80, bytes: "[tool.ruff.lint]\nselect = [\"E\"]\n".to_string(), after: Some("[project]".to_string()) },
        ],
        written: vec![],
    };
    for (record, expected) in [
        (renamed, r#"{"cut":[],"cut_to":null,"engine":"ruff","folder":"/work/repo","kind":"import","renamed":"/work/repo/ruff.toml.old","rules":"/work/repo/tao.toml","settings":"/work/repo/ruff.toml","time":"2026-12-10T08:00:00Z","written":[{"hash":"abc123","path":"/work/repo/tao-ruff.toml"}]}"#),
        (cut, r#"{"cut":[{"after":null,"bytes":"[tool.ruff]\nline-length = 100\n","offset":12},{"after":"[project]","bytes":"[tool.ruff.lint]\nselect = [\"E\"]\n","offset":80}],"cut_to":"/work/py/pyproject.toml.ruff.old","engine":"ruff","folder":"/work/py","kind":"import","renamed":null,"rules":"/work/py/tao.toml","settings":"/work/py/pyproject.toml","time":"2026-12-10T09:30:05Z","written":[]}"#),
    ] {
        assert_eq!(import_record_line(&record), expected, "{record:?}");
    }
}
