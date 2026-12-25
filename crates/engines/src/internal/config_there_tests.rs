// codechi:test zut
use crate::config_there::config_there;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn config_there_cases() {
    let files = FakeFiles::new()
        .with_file("src/file", "text")
        .with_file("src/bytes", b"\xff\xfe")
        .with_link("src/dangling", "gone");
    let denied = FakeFiles::new()
        .with_file("src/file", "text")
        .with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into()));
    for (name, path, fs, want) in [
        ("present", "src/file", &files, true),
        ("absent", "src/absent", &files, false),
        ("folder", "src", &files, false),
        ("dangling link", "src/dangling", &files, false),
        ("not UTF-8", "src/bytes", &files, true),
        ("failing read", "src/file", &denied, true),
    ] {
        assert_eq!(config_there(Path::new(path), fs), want, "{name}");
    }
}
