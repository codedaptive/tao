use ports::{FileError::*, FileKind, Files};
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};

pub(super) fn files_contract_rename_append(files: &impl Files, root: &Path) {
    let dir = files.make_temp_dir("contract").unwrap_or_else(|e| panic!("rename scratch: {e}"));
    let path = |name: &str| {
        let mut text = dir.as_os_str().to_owned();
        text.push(MAIN_SEPARATOR_STR);
        text.push(name);
        PathBuf::from(text)
    };
    assert_eq!(files.make_dir(&path("sub")), Ok(()));
    let notes = path("notes.txt");
    assert_eq!(files.read_info(&notes), Err(NotFound), "before first append");
    for (bytes, expected) in [(b"one", b"one".to_vec()), (b"two", b"onetwo".to_vec())] {
        assert_eq!(files.append(&notes, bytes), Ok(()), "append {bytes:?}");
        assert_eq!(files.read_bytes(&notes), Ok(expected), "after append {bytes:?}");
    }
    for (target, error) in [
        (path("missing/file"), NotFound),
        (path("notes.txt/file"), NotAFolder),
        (path("sub"), NotAFile),
        (path("notes.txt/"), NotAFolder),
        (path("sub/"), Exists),
        (path("missing/"), NotFound),
        (root.join("link"), Link),
        (root.join("dangling"), Link),
        #[cfg(unix)]
        (root.join("hard/pipe"), NotAFile),
    ] {
        assert_eq!(files.append(&target, b"extra"), Err(error), "append {target:?}");
    }
    assert_eq!(files.read_link_info(&root.join("dangling")).map(|info| info.kind), Ok(FileKind::Link));
    assert_eq!(files.read_link_info(&root.join("gone")), Err(NotFound), "dangling target after append");
    assert_eq!(files.read_bytes(&root.join("notes.txt")), Ok(b"hello\n".to_vec()));
    for (from, to, error) in [
        ("missing", "notes.txt", NotFound),
        ("notes.txt", "missing/file", NotFound),
        ("notes.txt", "sub", NotAFile),
        ("sub", "new", NotAFile),
        ("notes.txt", "notes.txt/file", NotAFolder),
        ("notes.txt", "notes.txt/", NotAFolder),
        ("notes.txt", "sub/", Exists),
        ("notes.txt", "missing/", NotFound),
        ("notes.txt/", "new", NotAFolder),
        ("notes.txt/.", "new", NotAFolder),
    ] {
        assert_eq!(files.rename(&path(from), &path(to)), Err(error), "rename {from} to {to}");
        assert_eq!(files.read_bytes(&notes), Ok(b"onetwo".to_vec()), "source intact after {from} to {to}");
    }
    let folder_link = root.join("sub-link");
    assert_eq!(files.rename(&notes, &folder_link), Err(NotAFile));
    assert_eq!(files.read_link_info(&folder_link).map(|info| info.kind), Ok(FileKind::Link));
    assert_eq!(files.read_bytes(&notes), Ok(b"onetwo".to_vec()));
    #[cfg(unix)]
    {
        let link = path("source-link");
        let moved = path("moved-link");
        assert_eq!(files.make_link(&notes, &link), Ok(()));
        let before = files.read_link_info(&link);
        assert_eq!(files.rename(&link, &moved), Ok(()));
        let after = files.read_link_info(&moved);
        assert_eq!(after.as_ref().map(|info| info.kind), Ok(FileKind::Link));
        assert_eq!(after, before);
        assert_eq!(files.read_link_info(&link), Err(NotFound));
        assert_eq!(files.read_bytes(&notes), Ok(b"onetwo".to_vec()));
    }
    assert_eq!(files.write_new_file(&dir, "old", b"replace", None), Ok(path("old")));
    for (from, to) in [("notes.txt", "old"), ("old", "new")] {
        assert_eq!(files.rename(&path(from), &path(to)), Ok(()), "rename {from} to {to}");
        assert_eq!(files.read_info(&path(from)), Err(NotFound), "moved {from}");
        assert_eq!(files.read_bytes(&path(to)), Ok(b"onetwo".to_vec()), "contents of {to}");
    }
    assert_eq!(files.remove_temp_dir(&dir), Ok(()));
}
