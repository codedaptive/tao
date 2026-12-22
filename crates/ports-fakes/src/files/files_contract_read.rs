use ports::{FileError::*, FileInfo, FileKind, Files};
use std::path::Path;

pub(super) fn files_contract_read(files: &impl Files, root: &Path) {
    for (name, expected) in [
        ("notes.txt", Ok(b"hello\n".to_vec())),
        ("link", Ok(b"hello\n".to_vec())),
        ("bin.dat", Ok(vec![0xff, 0xfe, 0x00])),
        ("sub", Err(NotAFile)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_bytes(&root.join(name)), expected, "read_bytes {name}");
    }

    let file = FileInfo { kind: FileKind::File, len: 6 };
    let folder = FileInfo { kind: FileKind::Folder, len: 0 };
    let link = FileInfo { kind: FileKind::Link, len: 0 };
    for (name, expected) in [
        ("notes.txt", Ok(file)),
        ("link", Ok(file)),
        ("sub", Ok(folder)),
        ("sub-link", Ok(folder)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_info(&root.join(name)), expected, "read_info {name}");
    }
    for (name, expected) in [
        ("notes.txt", Ok(file)),
        ("sub-link/inner.txt", Ok(file)),
        ("link", Ok(link)),
        ("sub-link", Ok(link)),
        ("sub", Ok(folder)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_link_info(&root.join(name)), expected, "read_link_info {name}");
    }
    for (name, expected) in [
        ("notes.txt", Ok(root.join("notes.txt"))),
        ("link", Ok(root.join("notes.txt"))),
        ("sub-link/inner.txt", Ok(root.join("sub").join("inner.txt"))),
        ("sub", Err(NotAFile)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.resolve_file(&root.join(name)), expected, "resolve_file {name}");
    }
}
