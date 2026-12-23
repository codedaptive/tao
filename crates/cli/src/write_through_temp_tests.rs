use crate::native_absolute::native_absolute;
use crate::write_through_temp::write_through_temp;
use ports::{FileError, FileKind, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::path::PathBuf;

#[test]
fn write_through_temp_replaces_only_after_a_complete_write() {
    let dir = PathBuf::from(native_absolute("work"));
    let dest = dir.join("x");
    let first = dir.join(format!(".x.{}.0.installing", std::process::id()));
    for (case, files, failure) in [
        ("replace", FakeFiles::new().with_file(&dest, b"longer content"), None),
        ("collision", FakeFiles::new().with_file(&first, b"keep"), None),
        ("folder", FakeFiles::new().with_folder(&dest), Some("not a regular file")),
        (
            "write",
            FakeFiles::new().with_file(&dest, b"original").with_failing_call(FilesOp::WriteNewFile, 1, FileError::Changed),
            Some("changed while it was opened"),
        ),
    ] {
        let result = write_through_temp(&files, &dest, b"new", Some(0o750));
        if let Some(why) = failure {
            assert_eq!(result.unwrap_err().to_string(), format!("{}: {why}", dest.display()), "{case}");
        } else {
            result.unwrap();
            assert_eq!(files.read_bytes(&dest).unwrap(), b"new", "{case}");
            assert_eq!(files.read_info(&dest).unwrap().mode, Some(0o750), "{case}");
        }
        match case {
            "folder" => assert_eq!(files.read_info(&dest).unwrap().kind, FileKind::Folder),
            "write" => assert_eq!(files.read_bytes(&dest).unwrap(), b"original"),
            "collision" => assert_eq!(files.read_bytes(&first).unwrap(), b"keep"),
            _ => {}
        }
        assert_eq!(files.list(&dir).unwrap().len(), if case == "collision" { 2 } else { 1 }, "{case}");
    }
}
