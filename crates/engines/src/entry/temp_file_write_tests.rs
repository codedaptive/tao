// codechi:test zut
use super::TempFile;
use ports::Files;
use ports_fakes::FakeFiles;

#[test]
fn write_creates_distinct_files_with_the_given_text() {
    let files = FakeFiles::new();
    let first = TempFile::write(&files, "config", "txt", "first text").ok().unwrap();
    let second = TempFile::write(&files, "config", "txt", "second text").ok().unwrap();

    assert_ne!(first.path, second.path);
    for (path, text) in [(&first.path, "first text"), (&second.path, "second text")] {
        assert_eq!(files.read_text(path).as_deref(), Ok(text), "{path:?}");
    }
}

#[test]
fn failed_temp_file_creation_leaves_no_entry() {
    use ports_fakes::FilesOp;
    let root = std::path::Path::new(if cfg!(windows) { r"C:\fake-temp" } else { "/fake-temp" });
    let op = FilesOp::MakeTempFile;
    let files = FakeFiles::new().with_failing_call(op, 1, ports::FileError::Changed);
    let result = TempFile::write(&files, "lint", "txt", "text");
    assert_eq!(result.err(), Some(ports::FileError::Changed), "{op:?}");
    assert_eq!(files.list(root), Ok(vec![]), "{op:?}");
}
