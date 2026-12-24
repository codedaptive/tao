use ports::{FileError::*, FileKind, Files};
use std::path::{Path, PathBuf};

fn marked(folder: &Path, name: &str) -> PathBuf {
    let mut text = folder.as_os_str().to_owned();
    text.push(std::path::MAIN_SEPARATOR_STR);
    text.push(name);
    text.into()
}

pub(super) fn files_contract_trailing(files: &impl Files, root: &Path) {
    for name in ["notes.txt/.", "notes.txt/"] {
        let path = marked(root, name);
        assert_eq!(files.read_text(&path), Err(NotAFolder), "read_text {name}");
        assert_eq!(files.read_bytes(&path), Err(NotAFolder), "read_bytes {name}");
        assert_eq!(files.read_info(&path), Err(NotAFolder), "read_info {name}");
        assert_eq!(files.read_link_info(&path), Err(NotAFolder), "read_link_info {name}");
        assert_eq!(files.resolve_file(&path), Err(NotAFolder), "resolve_file {name}");
        assert_eq!(files.resolve_dir(&path), Err(NotAFolder), "resolve_dir {name}");
        assert_eq!(files.list(&path), Err(NotAFolder), "list {name}");
        assert_eq!(files.read_head(&path, 100), None, "read_head {name}");
        assert_eq!(files.read_no_follow(root, &path), Err(NotAFolder), "read_no_follow {name}");
        assert_eq!(files.read_no_follow(&root.join("sub"), &path), Err(Outside), "read_no_follow sub {name}");
        assert_eq!(files.remove_entry(&path), Err(NotAFolder), "remove_entry {name}");
        assert_eq!(files.make_dir_all(&path), Err(NotAFolder), "make_dir_all {name}");
        assert_eq!(files.remove_temp_dir(&path), Err(NotAFolder), "remove_temp_dir {name}");
        assert_eq!(files.remove_temp_file(&path), Err(NotAFolder), "remove_temp_file {name}");
        assert_eq!(
            files.read_bytes(&root.join("notes.txt")),
            Ok(b"hello\n".to_vec()),
            "read_bytes notes.txt after removals {name}"
        );
        assert_eq!(
            files.copy_file(&root.join("notes.txt"), &path),
            Err(NotAFolder),
            "copy_file notes.txt to {name}"
        );
        assert_eq!(
            files.make_link(&root.join("notes.txt"), &path),
            Err(NotAFolder),
            "make_link notes.txt to {name}"
        );
        assert_eq!(files.make_dir(&path), Err(NotAFolder), "make_dir {name}");
    }

    assert_eq!(
        files.make_dir_all(&marked(&root.join("notes.txt").join("sub"), ".")),
        Err(NotAFolder),
        "make_dir_all notes.txt/sub/."
    );
    assert_eq!(
        files.read_info(&root.join("notes.txt")).map(|info| (info.kind, info.len)),
        Ok((FileKind::File, 6)),
        "notes.txt after make_dir_all notes.txt/sub/."
    );

    for name in ["sub/.", "sub/"] {
        let path = marked(root, name);
        assert_eq!(files.resolve_dir(&path), Ok(root.join("sub")), "resolve_dir {name}");
        assert_eq!(files.read_info(&path).map(|i| i.kind), Ok(FileKind::Folder), "read_info {name}");
        assert_eq!(files.make_dir_all(&path), Ok(()), "make_dir_all {name}");
    }
    assert_eq!(files.remove_temp_file(&marked(root, "sub/.")), Err(NotAFile), "remove_temp_file sub/.");
    assert_eq!(files.write_new_file(&marked(root, "notes.txt/"), "x.txt", b"x", None), Err(NotAFolder), "write_new_file notes.txt/");
    for (name, error) in [("link/", NotAFolder), ("sub-link/", Link)] {
        assert_eq!(files.read_no_follow(root, &marked(root, name)), Err(error), "read_no_follow {name}");
    }
    assert_eq!(
        files.read_link_info(&marked(root, "sub-link/")).map(|i| i.kind),
        Ok(FileKind::Folder),
        "read_link_info sub-link/"
    );

    for name in ["sub/.", "sub/", "sub-link/"] {
        let path = marked(root, name);
        assert_eq!(
            files.copy_file(&root.join("notes.txt"), &path),
            Err(Exists),
            "copy_file notes.txt to {name}"
        );
        assert_eq!(
            files.make_link(&root.join("notes.txt"), &path),
            Err(Exists),
            "make_link notes.txt to {name}"
        );
        assert_eq!(files.make_dir(&path), Err(Exists), "make_dir {name}");
    }

    let sub_trailing = marked(root, "sub/");
    assert!(
        matches!(files.remove_entry(&sub_trailing), Err(Other(_))),
        "remove_entry {sub_trailing:?}"
    );
    assert!(files.read_info(&root.join("sub/inner.txt")).is_ok(), "read_info sub/inner.txt");
    assert_eq!(
        files.remove_entry(&marked(root, "sub-link/")),
        Err(NotAFolder),
        "remove_entry sub-link/"
    );
    assert_eq!(
        files.read_link_info(&root.join("sub-link")).map(|i| i.kind),
        Ok(FileKind::Link),
        "read_link_info sub-link after remove_entry"
    );

    let tmp = files.make_temp_dir("contract").unwrap_or_else(|e| panic!("make scratch: {e}"));
    let dir = files.resolve_dir(&tmp).unwrap_or_else(|e| panic!("resolve make scratch: {e}"));
    for name in ["notes.txt/.", "notes.txt/"] {
        let source = marked(root, name);
        assert_eq!(files.copy_file(&source, &dir.join("copy-new")), Err(NotAFolder), "copy_file {name} to copy-new");
        assert_eq!(files.read_info(&dir.join("copy-new")), Err(NotFound), "read_info copy-new after copy_file {name}");
        assert_eq!(files.make_link(&source, &dir.join("new-link")), Err(NotAFolder), "make_link {name} to new-link");
        assert_eq!(files.read_link_info(&dir.join("new-link")), Err(NotFound), "read_link_info new-link after make_link {name}");
    }
    let written = root.join("sub").join("x.txt");
    let returned = files.write_new_file(&marked(root, "sub/."), "x.txt", b"x", None)
        .unwrap_or_else(|e| panic!("write_new_file sub/.: {e}"));
    for path in [&returned, &written] {
        assert_eq!(files.read_bytes(path), Ok(b"x".to_vec()), "read_bytes {path:?}");
    }
    assert_eq!(files.remove_entry(&written), Ok(()), "remove_entry sub/x.txt");
    let new = marked(&dir, "new/");
    assert_eq!(files.copy_file(&root.join("notes.txt"), &new), Err(NotFound), "copy_file notes.txt to {new:?}");
    assert_eq!(files.make_link(&root.join("notes.txt"), &new), Err(NotFound), "make_link notes.txt to {new:?}");
    for name in ["new/.", "new/./"] {
        let path = marked(&dir, name);
        assert_eq!(files.copy_file(&root.join("notes.txt"), &path), Err(NotFound), "copy_file notes.txt to {name}");
        assert_eq!(files.make_link(&root.join("notes.txt"), &path), Err(NotFound), "make_link notes.txt to {name}");
        assert_eq!(files.make_dir(&path), Err(NotFound), "make_dir {name}");
        if name == "new/." {
            assert_eq!(files.make_dir_all(&path), Err(NotFound), "make_dir_all {name}");
            assert_eq!(files.write_new_file(&path, "x.txt", b"x", None), Err(NotFound), "write_new_file {name}");
            assert_eq!(files.remove_temp_dir(&path), Err(NotFound), "remove_temp_dir {name}");
        }
    }
    assert_eq!(files.read_info(&dir.join("new")), Err(NotFound), "read_info new after failed creates");
    assert_eq!(files.make_dir(&new), Ok(()), "make_dir {new:?}");
    assert_eq!(files.read_info(&dir.join("new")).map(|i| i.kind), Ok(FileKind::Folder), "read_info new");
    assert_eq!(files.remove_entry(&new), Ok(()), "remove_entry {new:?}");
    assert_eq!(files.read_info(&dir.join("new")), Err(NotFound), "read_info new after remove_entry");

    let empty = dir.join("empty");
    let empty_link = dir.join("empty-link");
    assert_eq!(files.make_dir(&empty), Ok(()), "make_dir {empty:?}");
    assert_eq!(files.make_link(&empty, &empty_link), Ok(()), "make_link empty to {empty_link:?}");
    assert_eq!(files.remove_entry(&marked(&dir, "empty-link/")), Err(NotAFolder), "remove_entry empty-link/");
    assert_eq!(files.read_info(&empty).map(|i| i.kind), Ok(FileKind::Folder), "read_info empty");
    assert_eq!(files.read_link_info(&empty_link).map(|i| i.kind), Ok(FileKind::Link), "read_link_info empty-link");
    assert_eq!(files.remove_entry(&empty_link), Ok(()), "remove_entry empty-link");
    assert_eq!(files.remove_entry(&marked(&dir, "empty/.")), Ok(()), "remove_entry empty/.");
    assert_eq!(files.read_info(&empty), Err(NotFound), "read_info empty after remove_entry");
    assert_eq!(files.remove_temp_dir(&tmp), Ok(()), "remove_temp_dir {tmp:?}");
}
