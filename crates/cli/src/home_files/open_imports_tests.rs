// codechi:test zut

use super::{ImportRecord, WrittenFile, import_record_line, open_imports};
use crate::ruff_import::pyproject::CutPiece;

fn renamed_import() -> ImportRecord {
    ImportRecord {
        time: "2026-12-10T08:00:00Z".to_string(),
        folder: "/work/repo".to_string(),
        rules: "/work/repo/tao.toml".to_string(),
        settings: "/work/repo/.ruff.toml".to_string(),
        renamed: Some("/work/repo/.ruff.toml.old".to_string()),
        cut_to: None,
        cut: vec![],
        written: vec![WrittenFile { path: "/work/repo/tao-ruff.toml".to_string(), hash: "abc123".to_string() }],
    }
}

fn cut_import() -> ImportRecord {
    ImportRecord {
        time: "2026-12-10T09:30:05Z".to_string(),
        folder: "/work/repo".to_string(),
        rules: "/work/repo/tao.toml".to_string(),
        settings: "/work/repo/pyproject.toml".to_string(),
        renamed: None,
        cut_to: Some("/work/repo/pyproject.toml.ruff.old".to_string()),
        cut: vec![
            CutPiece { offset: 0, bytes: "[tool.ruff]\nline-length = 100\n".to_string(), after: None },
            CutPiece { offset: 64, bytes: "[tool.ruff.lint]\nignore = [\"E501\"]\n".to_string(), after: Some("[project]".to_string()) },
        ],
        written: vec![
            WrittenFile { path: "/work/repo/tao.toml".to_string(), hash: "d1".to_string() },
            WrittenFile { path: "/work/repo/tao-ruff.toml".to_string(), hash: "d2".to_string() },
        ],
    }
}

const RESTORE_RENAMED: &str = r#"{"folder":"/work/repo","import":"2026-12-10T08:00:00Z","kind":"restore","time":"2026-12-11T10:00:00Z"}"#;
const RESTORE_OTHER_FOLDER: &str = r#"{"folder":"/work/other","import":"2026-12-10T08:00:00Z","kind":"restore","time":"2026-12-11T10:00:00Z"}"#;

#[test]
fn open_imports_keeps_the_imports_no_later_restore_closes() {
    let renamed = import_record_line(&renamed_import());
    let cut = import_record_line(&cut_import());
    let mut unknown: serde_json::Value = serde_json::from_str(&renamed).unwrap();
    unknown["kind"] = serde_json::json!("unknown");
    let unknown = unknown.to_string();
    let mut engine: serde_json::Value = serde_json::from_str(&renamed).unwrap();
    engine["engine"] = serde_json::json!("other");
    let engine = engine.to_string();
    let mut missing_engine: serde_json::Value = serde_json::from_str(&renamed).unwrap();
    missing_engine.as_object_mut().unwrap().remove("engine");
    let missing_engine = missing_engine.to_string();
    let mut bad_cut: serde_json::Value = serde_json::from_str(&cut).unwrap();
    bad_cut["cut"][0]["offset"] = serde_json::json!("invalid");
    let bad_cut = bad_cut.to_string();
    let mut bad_written: serde_json::Value = serde_json::from_str(&renamed).unwrap();
    bad_written["written"][0].as_object_mut().unwrap().remove("hash");
    let bad_written = bad_written.to_string();
    let mut missing_renamed: serde_json::Value = serde_json::from_str(&renamed).unwrap();
    missing_renamed.as_object_mut().unwrap().remove("renamed");
    let missing_renamed = missing_renamed.to_string();
    let mut numeric_cut_to: serde_json::Value = serde_json::from_str(&renamed).unwrap();
    numeric_cut_to["cut_to"] = serde_json::json!(1);
    let numeric_cut_to = numeric_cut_to.to_string();
    for (name, lines, expected) in [
        ("none", vec![], vec![]),
        ("one open", vec![renamed.as_str()], vec![renamed_import()]),
        ("one closed", vec![renamed.as_str(), RESTORE_RENAMED], vec![]),
        ("restore closes duplicate imports", vec![renamed.as_str(), renamed.as_str(), RESTORE_RENAMED], vec![]),
        ("unknown kind", vec![unknown.as_str()], vec![]),
        ("other engine", vec![engine.as_str()], vec![]),
        ("missing engine", vec![missing_engine.as_str()], vec![]),
        ("malformed cut piece", vec![bad_cut.as_str()], vec![]),
        ("written file missing hash", vec![bad_written.as_str()], vec![]),
        ("missing renamed", vec![missing_renamed.as_str()], vec![]),
        ("numeric cut_to", vec![numeric_cut_to.as_str()], vec![]),
        ("a restore of another folder", vec![renamed.as_str(), RESTORE_OTHER_FOLDER], vec![renamed_import()]),
        ("a restore before the import", vec![RESTORE_RENAMED, renamed.as_str()], vec![renamed_import()]),
        ("two imports one closed", vec![renamed.as_str(), cut.as_str(), RESTORE_RENAMED], vec![cut_import()]),
        ("two open imports of one folder, newest first", vec![renamed.as_str(), cut.as_str()], vec![cut_import(), renamed_import()]),
        (
            "bad lines skipped",
            vec![
                "not json",
                renamed.as_str(),
                r#"{"kind":"import","time":"2026-12-10T09:30:05Z","folder":"/work/repo"}"#,
                r#"{"kind":"restore","folder":"/work/repo","import":"2026-12-10T08:00:00Z"}"#,
            ],
            vec![renamed_import()],
        ),
    ] {
        assert_eq!(open_imports(&lines.join("\n")), expected, "{name}");
    }
}

#[test]
fn open_imports_reads_back_what_import_record_line_wrote() {
    for (written, expected) in [
        (vec![renamed_import()], vec![renamed_import()]),
        (vec![cut_import()], vec![cut_import()]),
        (vec![renamed_import(), cut_import()], vec![cut_import(), renamed_import()]),
    ] {
        let text: String = written.iter().map(|record| import_record_line(record) + "\n").collect();
        assert_eq!(open_imports(&text), expected);
    }
}
