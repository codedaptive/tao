// codechi:test zut
use crate::is_file_at::is_file_at;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn is_file_at_cases() {
    let files = FakeFiles::new()
        .with_file("file", "")
        .with_folder("folder")
        .with_link("dangling", "absent")
        .with_link("alias", "file");
    let denied = FileError::Other("permission denied".into());
    let failing = FakeFiles::new().with_file("file", "").with_failing_call(FilesOp::ReadInfo, 1, denied.clone());
    let not_a_folder = FakeFiles::new().with_file("file", "").with_failing_call(FilesOp::ReadInfo, 1, FileError::NotAFolder);
    let not_a_file = FakeFiles::new().with_file("file", "").with_failing_call(FilesOp::ReadInfo, 1, FileError::NotAFile);
    let mut wrong = Vec::new();
    for (row, (files, path, expected)) in [
        (&files, "absent", Ok(false)),
        (&files, "file", Ok(true)),
        (&files, "folder", Ok(false)),
        (&files, "dangling", Ok(false)),
        (&files, "alias", Ok(true)),
        (&failing, "file", Err(denied)),
        (&not_a_folder, "file", Ok(false)),
        (&not_a_file, "file", Ok(false)),
    ].into_iter().enumerate() {
        let actual = is_file_at(files, Path::new(path));
        if actual != expected {
            wrong.push(format!("row {row}, {path}: got {actual:?}, want {expected:?}"));
        }
        eprintln!("row {row}, {path}: {}", if actual == expected { "passed" } else { "FAILED" });
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
