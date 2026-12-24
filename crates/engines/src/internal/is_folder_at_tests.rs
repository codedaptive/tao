// codechi:test zut
use crate::is_folder_at::is_folder_at;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn is_folder_at_cases() {
    let files = FakeFiles::new()
        .with_file("file", "")
        .with_folder("folder")
        .with_link("dangling", "absent")
        .with_link("alias", "folder");
    for (path, expected) in [
        ("absent", false),
        ("file", false),
        ("folder", true),
        ("dangling", false),
        ("alias", true),
    ] {
        assert_eq!(is_folder_at(&files, Path::new(path)), expected, "{path}");
    }
}
