// codechi:test zut
use super::{FakeFiles, FilesOp, ScenarioEntry};
use ports::{FileError, Files};
use std::path::PathBuf;

#[test]
fn change_after_replaces_removes_or_inserts_entries() {
    #[cfg(windows)]
    let root = PathBuf::from(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = PathBuf::from("/fake/root");
    let file = root.join("file");
    let files = FakeFiles::new().with_file(&file, b"old")
        .with_change_after(FilesOp::ReadBytes, 2, &file, Some(ScenarioEntry::File(b"new".to_vec())));
    for (call, expected) in [(1, b"old"), (2, b"old"), (3, b"new")] {
        assert_eq!(files.read_bytes(&file), Ok(expected.to_vec()), "read_bytes call {call}");
    }
    let dir = root.join("dir");
    let files = FakeFiles::new().with_folder(&dir).with_change_after(FilesOp::ResolveDir, 1, &dir, None);
    for (call, expected) in [(1, Ok(dir.clone())), (2, Err(FileError::NotFound))] {
        assert_eq!(files.resolve_dir(&dir), expected, "resolve_dir call {call}");
    }
    for name in ["replace file", "remove subtree", "insert with parents"] {
        let subtree = root.join("subtree");
        let child = subtree.join("child");
        let added = root.join("new/parent/entry");
        let (path, entry) = match name {
            "replace file" => (file.clone(), Some(ScenarioEntry::File(b"replacement".to_vec()))),
            "remove subtree" => (subtree.clone(), None),
            "insert with parents" => (added.clone(), Some(ScenarioEntry::File(b"new".to_vec()))),
            _ => unreachable!(),
        };
        let files = FakeFiles::new().with_file(&file, b"old")
            .with_file(&child, b"child")
            .with_change_after(FilesOp::ReadInfo, 1, &path, entry);
        let before = files.read_info(&file).unwrap();
        match name {
            "replace file" => {
                let after = files.read_info(&file).unwrap();
                assert_eq!(before.len, 3, "{name}");
                assert_eq!(after.len, 11, "{name}");
                assert!(before.identity.is_some(), "{name}");
                assert!(after.identity.is_some(), "{name}");
                assert_ne!(before.identity, after.identity, "{name}");
                assert_eq!(files.read_bytes(&file), Ok(b"replacement".to_vec()), "{name}");
            }
            "remove subtree" => {
                assert_eq!(files.read_info(&subtree), Err(FileError::NotFound), "{name}");
                assert_eq!(files.read_info(&child), Err(FileError::NotFound), "{name}");
            }
            "insert with parents" => {
                assert_eq!(files.read_bytes(&added), Ok(b"new".to_vec()), "{name}");
                assert!(files.list(&root.join("new/parent")).is_ok(), "{name}");
            }
            _ => unreachable!(),
        }
    }
}
