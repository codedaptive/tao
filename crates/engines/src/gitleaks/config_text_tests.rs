// codechi:test zut
use super::config_text;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn config_text_cases() {
    let path = Path::new("/r/a");
    for (label, files, expected) in [
        ("absent", FakeFiles::new(), Ok(None)),
        ("file", FakeFiles::new().with_file(path, "x = 1\n"), Ok(Some("x = 1\n".into()))),
        ("folder", FakeFiles::new().with_folder(path), Err("not a regular file".into())),
        (
            "unreadable file",
            FakeFiles::new().with_file(path, "x = 1\n")
                .with_failing_call(FilesOp::ReadBytes, 1, FileError::Other("permission denied".into())),
            Err("permission denied".into()),
        ),
        ("invalid UTF-8", FakeFiles::new().with_file(path, b"\xffx"), Err("not UTF-8 text".into())),
    ] {
        assert_eq!(config_text(path, &files), expected, "{label}");
    }
}
