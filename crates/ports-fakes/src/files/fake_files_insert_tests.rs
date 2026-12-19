// codechi:test zut
use super::FakeFiles;
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn a_second_entry_at_a_path_replaces_the_first() {
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let path = root.join("notes.txt");
    for (case, files, expected) in [
        (
            "file replaces file",
            FakeFiles::new().with_file(&path, "one").with_file(&path, "two"),
            Ok("two".to_owned()),
        ),
        (
            "folder replaces file",
            FakeFiles::new().with_file(&path, "one").with_folder(&path),
            Err(FileError::NotAFile),
        ),
    ] {
        assert_eq!(files.read_text(&path), expected, "{case}");
    }
}
