// codechi:test zut
use super::FakeFiles;
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn replacing_a_hard_link_retires_its_identity() {
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let a = root.join("a");
    let b = root.join("b");
    for (case, files, expected) in [
        (
            "overwritten hard link",
            FakeFiles::new().with_file(&a, "one").with_hard_link(&b, &a).with_file(&b, "two"),
            Ok(b"one".to_vec()),
        ),
        (
            "hard link remains",
            FakeFiles::new().with_file(&a, "one").with_hard_link(&b, &a),
            Err(FileError::HardLinked),
        ),
    ] {
        assert_eq!(files.read_single_link(&root, &a), expected, "{case}");
    }
}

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
