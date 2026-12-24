// codechi:test zut
use crate::native_absolute::native_absolute;
use crate::write_through_temp::write_through_temp;
use ports::{FileError, FileKind, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::io::ErrorKind;
use std::path::PathBuf;

#[test]
fn write_through_temp_replaces_only_after_a_complete_write() {
    let dir = PathBuf::from(native_absolute("work"));
    let dest = dir.join("x");
    let first = dir.join(format!(".x.{}.0.installing", std::process::id()));
    for (case, files, failure) in [
        ("replace", FakeFiles::new().with_file(&dest, b"longer content"), None),
        ("collision", FakeFiles::new().with_file(&first, b"keep"), None),
        ("folder", FakeFiles::new().with_folder(&dest), Some((ErrorKind::Other, "not a regular file"))),
        (
            "write",
            FakeFiles::new().with_file(&dest, b"original").with_failing_call(FilesOp::WriteNewFile, 1, FileError::Changed),
            Some((ErrorKind::Other, "changed while it was opened")),
        ),
        (
            "rename and cleanup fail",
            FakeFiles::new()
                .with_folder(&dir)
                .with_failing_call(FilesOp::Rename, 1, FileError::Exists)
                .with_failing_call(FilesOp::RemoveTempFile, 1, FileError::NotFound),
            Some((ErrorKind::AlreadyExists, "already exists")),
        ),
    ] {
        let result = write_through_temp(&files, &dest, b"new", Some(0o750));
        if let Some((kind, why)) = failure {
            let error = result.expect_err(case);
            assert_eq!(error.kind(), kind, "{case}");
            assert_eq!(error.to_string(), format!("{}: {why}", dest.display()), "{case}");
        } else {
            result.unwrap();
            assert_eq!(files.read_bytes(&dest).unwrap(), b"new", "{case}");
            assert_eq!(files.read_info(&dest).unwrap().mode, Some(0o750), "{case}");
        }
        match case {
            "folder" => assert_eq!(files.read_info(&dest).unwrap().kind, FileKind::Folder),
            "write" => assert_eq!(files.read_bytes(&dest).unwrap(), b"original"),
            "rename and cleanup fail" => assert_eq!(files.read_bytes(&first).unwrap(), b"new", "{case}"),
            "collision" => assert_eq!(files.read_bytes(&first).unwrap(), b"keep"),
            _ => {}
        }
        assert_eq!(files.list(&dir).unwrap().len(), if case == "collision" { 2 } else { 1 }, "{case}");
    }
}
