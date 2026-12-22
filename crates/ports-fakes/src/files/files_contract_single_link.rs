use ports::{FileError::*, Files};
use std::path::Path;

pub(super) fn files_contract_single_link(files: &impl Files, root: &Path) {
    for (folder, name, expected) in [
        (root, "notes.txt", Ok(b"hello\n".to_vec())),
        (root, "hard/one.txt", Err(HardLinked)),
        (root, "hard/two.txt", Err(HardLinked)),
        (root, "link", Err(Link)),
        (root, "sub-link/inner.txt", Err(Link)),
        (root, "notes.txt/inner.txt", Err(Link)),
        #[cfg(unix)]
        (root, "hard/locked/in.txt", Err(FolderUnreadable(root.join("hard/locked")))),
        #[cfg(unix)]
        (&root.join("hard/locked"), "hard/locked/in.txt", Err(FolderUnreadable(root.join("hard/locked")))),
        #[cfg(unix)]
        (root, "hard/pipe", Err(NotAFile)),
        (root, "sub", Err(NotAFile)),
        (root, "missing.txt", Err(NotFound)),
        (&root.join("sub"), "notes.txt", Err(Outside)),
    ] {
        assert_eq!(files.read_single_link(folder, &root.join(name)), expected, "read_single_link {folder:?} {name}");
    }
    assert_eq!(files.remove_entry(&root.join("hard/two.txt")), Ok(()));
    assert!(files.write_new_file(&root.join("hard"), "two.txt", b"other\n", None).is_ok());
    for (name, expected) in [("one.txt", b"one\n".as_slice()), ("two.txt", b"other\n".as_slice())] {
        assert_eq!(files.read_single_link(root, &root.join("hard").join(name)), Ok(expected.to_vec()), "{name}");
    }
}
