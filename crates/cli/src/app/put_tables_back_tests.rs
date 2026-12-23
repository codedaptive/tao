// codechi:test zut
use super::failing_out::FailingOut;
use super::put_tables_back::put_tables_back;
use crate::home_files::ImportRecord;
use crate::ruff_import::pyproject::CutPiece;
use ports::{FileError, Files};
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
    for (case, files, kind) in [
        ("gone", FakeFiles::new(), std::io::ErrorKind::NotFound),
        (
            "unreadable",
            FakeFiles::new().with_file(&pyproject, "[project]\n")
                .with_failing_call(FilesOp::ReadText, 1, FileError::Other("unreadable".into())),
            std::io::ErrorKind::Other,
        ),
    ] {
        let mut out = Vec::new();
        let error = put_tables_back(&files, &record, &pyproject, &mut out).expect_err(case);
        assert!(error.to_string().contains(&record.settings), "{case}: {error}");
        assert_eq!(error.kind(), kind, "{case}: {error}");
        assert!(out.is_empty(), "{case}");
    }

    let files = FakeFiles::new().with_file(&pyproject, "[project]\n");
    let record = ImportRecord {
        cut: vec![CutPiece { offset: 0, bytes: "[tool.ruff]\nline-length = 88\n".into(), after: None }],
        ..record
    };
    let mut out = FailingOut::after(0);
    put_tables_back(&files, &record, &pyproject, &mut out).unwrap();
    assert!(out.written.is_empty());
    assert_eq!(files.read_text(&pyproject).unwrap(), "[tool.ruff]\nline-length = 88\n[project]\n");
}
