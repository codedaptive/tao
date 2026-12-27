use ports::{FileError::*, Files};
use std::path::Path;

pub(super) fn files_contract_still_linked(files: &impl Files, root: &Path) {
    for (folder, name, expected) in [
        (root, "notes.txt", Ok(b"hello\n".to_vec())),
        (root, "hard/one.txt", Ok(b"one\n".to_vec())),
        (root, "hard/two.txt", Ok(b"one\n".to_vec())),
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
        assert_eq!(files.read_still_linked(folder, &root.join(name)), expected, "read_still_linked {folder:?} {name}");
    }
}
