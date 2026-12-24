// codechi:test zut
use super::ignore_text;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn ignore_text_cases() {
    let path = Path::new("/r/.gitleaksignore");
    let file = || FakeFiles::new().with_file(path, "x:y:1\n");
    for (label, files, expected) in [
        ("absent", FakeFiles::new(), Ok(None)),
        ("file", file(), Ok(Some("x:y:1\n".into()))),
        ("folder", FakeFiles::new().with_folder(path), Ok(None)),
        ("folder link", FakeFiles::new().with_folder("/r/dir").with_link(path, "dir"), Ok(None)),
        ("dangling link", FakeFiles::new().with_link(path, "missing"), Ok(None)),
        ("under a file", FakeFiles::new().with_file("/r", "x"), Ok(None)),
        ("pipe", FakeFiles::new().with_fifo(path), Err("not a regular file".into())),
        ("pipe link", FakeFiles::new().with_fifo("/r/pipe").with_link(path, "pipe"), Err("not a regular file".into())),
        (
            "unreadable bytes",
            file().with_failing_call(FilesOp::ReadBytes, 1, FileError::Other("permission denied".into())),
            Err("permission denied".into()),
        ),
        (
            "unreadable metadata",
            file().with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("access denied".into())),
            Err("access denied".into()),
        ),
        ("invalid UTF-8", FakeFiles::new().with_file(path, b"\xffx"), Ok(Some("\u{FFFD}x".into()))),
    ] {
        assert_eq!(ignore_text(path, &files), expected, "{label}");
    }
}
