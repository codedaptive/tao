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
    for (files, path, expected) in [
        (&files, "absent", Ok(false)),
        (&files, "file", Ok(true)),
        (&files, "folder", Ok(false)),
        (&files, "dangling", Ok(false)),
        (&files, "alias", Ok(true)),
        (&failing, "file", Err(denied)),
    ] {
        assert_eq!(is_file_at(files, Path::new(path)), expected, "{path}");
    }
}
