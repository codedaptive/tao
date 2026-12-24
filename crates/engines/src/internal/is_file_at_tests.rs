// codechi:test zut
use crate::is_file_at::is_file_at;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn is_file_at_cases() {
    let files = FakeFiles::new()
        .with_file("file", "")
        .with_folder("folder")
        .with_link("dangling", "absent")
        .with_link("alias", "file");
    for (path, expected) in [
        ("absent", false),
        ("file", true),
        ("folder", false),
        ("dangling", false),
        ("alias", true),
    ] {
        assert_eq!(is_file_at(&files, Path::new(path)), expected, "{path}");
    }
}
