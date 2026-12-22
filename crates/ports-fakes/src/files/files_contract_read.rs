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
    for name in ["notes.txt", "link"] {
        assert_eq!(files.read_info(&root.join(name)), Ok(file), "read_info {name}");
    }
    for name in ["notes.txt", "sub-link/inner.txt"] {
        assert_eq!(files.read_link_info(&root.join(name)), Ok(file), "read_link_info {name}");
    }
    for (name, expected) in [
        ("sub", Ok(FileKind::Folder)),
        ("sub-link", Ok(FileKind::Folder)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_info(&root.join(name)).map(|i| i.kind), expected, "read_info {name}");
    }
    for (name, expected) in [
        ("link", Ok(FileKind::Link)),
        ("sub-link", Ok(FileKind::Link)),
        ("sub", Ok(FileKind::Folder)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_link_info(&root.join(name)).map(|i| i.kind), expected, "read_link_info {name}");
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
