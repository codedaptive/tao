use super::put_tables_back::put_tables_back;
use crate::home_files::ImportRecord;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn put_tables_back_rows() {
    let folder = Path::new(if cfg!(windows) { r"C:\p" } else { "/p" });
    let pyproject = folder.join("pyproject.toml");
    let record = ImportRecord {
        time: "2023-11-14T22:13:20Z".into(),
        folder: folder.display().to_string(),
        rules: folder.join("tao.toml").display().to_string(),
        settings: pyproject.display().to_string(),
        renamed: None,
        cut_to: Some(folder.join("pyproject.toml.ruff.old").display().to_string()),
        cut: vec![],
        written: vec![],
    };
    for (case, files, cause) in [
        ("gone", FakeFiles::new(), None),
        (
            "unreadable",
            FakeFiles::new().with_file(&pyproject, "[project]\n")
                .with_failing_call(FilesOp::ReadText, 1, FileError::Other("denied".into())),
            Some("denied"),
        ),
    ] {
        let mut out = Vec::new();
        let error = put_tables_back(&files, &record, &pyproject, &mut out).expect_err(case).to_string();
        assert!(error.contains(&record.settings), "{case}: {error}");
        if let Some(cause) = cause {
            assert!(error.contains(cause), "{case}: {error}");
        }
        assert!(out.is_empty(), "{case}");
    }
}
