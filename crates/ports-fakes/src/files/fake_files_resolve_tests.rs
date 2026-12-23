// codechi:test zut
use super::FakeFiles;
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn resolve_cases() {
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let files = FakeFiles::new()
        .with_link(root.join("a"), "b")
        .with_link(root.join("b"), "a")
        .with_folder(root.join("sub"))
        .with_file(root.join("notes.txt"), "root notes");
    for (path, expected) in [
        ("a", Err(FileError::Link)),
        ("sub/../notes.txt", Ok("root notes".to_owned())),
        ("notes.txt/x", Err(FileError::NotAFolder)),
    ] {
        assert_eq!(files.read_text(&root.join(path)), expected, "{path}");
    }
}
