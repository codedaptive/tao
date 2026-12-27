use ports::{FileError::*, FileKind, Files};
use std::path::Path;

pub(super) fn files_contract_read(files: &impl Files, root: &Path, reparse_real: bool) {
    for (name, link_expected, target_expected) in [
        ("link", Ok(reparse_real), Some(Ok(false))),
        ("dangling", Ok(reparse_real), Some(Err(NotFound))),
        ("sub-link", Ok(reparse_real), Some(Ok(false))),
        ("junction", Ok(reparse_real), Some(Ok(false))),
        ("notes.txt", Ok(false), Some(Ok(false))),
        ("sub", Ok(false), Some(Ok(false))),
        ("sub-link/inner.txt", Ok(false), None),
        ("missing.txt", Err(NotFound), None),
    ] {
        assert_eq!(files.read_link_info(&root.join(name)).map(|info| info.reparse_point), link_expected, "read_link_info reparse {name}");
        if let Some(expected) = target_expected {
            assert_eq!(files.read_info(&root.join(name)).map(|info| info.reparse_point), expected, "read_info reparse {name}");
        }
    }

    for (name, expected) in [
        ("notes.txt", Ok(b"hello\n".to_vec())),
        ("link", Ok(b"hello\n".to_vec())),
        ("bin.dat", Ok(vec![0xff, 0xfe, 0x00])),
        ("sub", Err(NotAFile)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_bytes(&root.join(name)), expected, "read_bytes {name}");
    }

    let file = (FileKind::File, 6);
    let folder = (FileKind::Folder, 0);
    let link = (FileKind::Link, 0);
    for (name, expected) in [
        ("notes.txt", Ok(file)),
        ("link", Ok(file)),
        ("sub", Ok(folder)),
        ("sub-link", Ok(folder)),
        ("junction", Ok(folder)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_info(&root.join(name)).map(|info| (info.kind, info.len)), expected, "read_info {name}");
    }
    for (name, expected) in [
        ("notes.txt", Ok(file)),
        ("sub-link/inner.txt", Ok(file)),
        ("link", Ok(link)),
        ("sub-link", Ok(link)),
        ("junction", Ok(link)),
        ("sub", Ok(folder)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_link_info(&root.join(name)).map(|info| (info.kind, info.len)), expected, "read_link_info {name}");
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
    #[cfg(unix)]
    {
        let pipe = root.join("hard/pipe");
        let other = Ok((FileKind::Other, 0));
        assert_eq!(files.read_info(&pipe).map(|info| (info.kind, info.len)), other, "read_info hard/pipe");
        assert_eq!(files.read_link_info(&pipe).map(|info| (info.kind, info.len)), other, "read_link_info hard/pipe");
        let copy = root.join("hard/pipe-copy");
        let listed = files.list(&root.join("hard")).map(|list| list.into_iter().find(|e| e.name == "pipe").map(|e| e.kind));
        assert_eq!(
            (
                listed,
                files.read_bytes(&pipe),
                files.read_text(&pipe),
                files.resolve_file(&pipe),
                files.read_head(&pipe, 100),
                files.copy_file(&pipe, &copy),
                files.read_link_info(&copy).map(drop),
                files.read_info(&pipe).map(|info| info.mode),
            ),
            (
                Ok(Some(FileKind::Other)),
                Err(NotAFile),
                Err(NotAFile),
                Err(NotAFile),
                None,
                Err(NotAFile),
                Err(NotFound),
                Ok(Some(0o600)),
            ),
            "list kind, read_bytes, read_text, resolve_file, read_head, copy_file, copy made, mode at hard/pipe"
        );
    }
}
