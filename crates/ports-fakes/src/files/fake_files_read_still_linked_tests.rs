// codechi:test zut
use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn read_still_linked_checks_changes_and_accepts_hard_links() {
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let replace = || Some(Some(ScenarioEntry::File(b"new\n".to_vec())));
    for (name, change, hard_link, read_name, expected) in [
        ("unlinked during call", Some(None), false, "one.txt", Err(FileError::Changed)),
        ("hard link original", None, true, "one.txt", Ok(b"one\n".to_vec())),
        ("hard link second name", None, true, "two.txt", Ok(b"one\n".to_vec())),
        ("untouched single file", None, false, "one.txt", Ok(b"one\n".to_vec())),
        ("hard pair, opened name unlinked during call", Some(None), true, "one.txt", Ok(b"one\n".to_vec())),
        ("only name replaced during call", replace(), false, "one.txt", Err(FileError::Changed)),
        ("hard pair, opened name replaced during call", replace(), true, "one.txt", Ok(b"one\n".to_vec())),
    ] {
        let path = root.join("one.txt");
        let mut files = FakeFiles::new().with_file(&path, b"one\n");
        if hard_link {
            files = files.with_hard_link(root.join("two.txt"), &path);
        }
        if let Some(entry) = change {
            files = files.with_change_after(FilesOp::ReadStillLinked, 1, &path, entry);
        }
        assert_eq!(files.read_still_linked(&root, &root.join(read_name)), expected, "{name}");
    }
}
