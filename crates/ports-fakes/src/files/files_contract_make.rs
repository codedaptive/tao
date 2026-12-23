use ports::{DirEntry, FileError::*, FileKind, Files};
use std::path::Path;

pub(super) fn files_contract_make(files: &impl Files, root: &Path) {
    let tmp = files.make_temp_dir("contract").unwrap_or_else(|e| panic!("make scratch: {e}"));
    let dir = files.resolve_dir(&tmp).unwrap_or_else(|e| panic!("resolve make scratch: {e}"));
    for (from, to, expected) in [
        ("notes.txt", "copy", Ok(())),
        ("bin.dat", "copy", Err(Exists)),
        ("sub", "folder-copy", Err(NotAFile)),
        ("missing.txt", "missing-copy", Err(NotFound)),
        ("notes.txt", "missing/copy", Err(NotFound)),
        ("link", "link-copy", Ok(())),
    ] {
        assert_eq!(files.copy_file(&root.join(from), &dir.join(to)), expected, "copy_file {from} to {to}");
    }
    for path in [root.join("notes.txt"), dir.join("copy"), dir.join("link-copy")] {
        assert_eq!(files.read_bytes(&path), Ok(b"hello\n".to_vec()), "copy_file contents {path:?}");
    }

    assert_eq!(files.make_link(&root.join("sub"), &dir.join("alias")), Ok(()), "make folder alias");
    for (name, expected) in [
        ("new", Ok(())),
        ("new", Err(Exists)),
        ("missing/new", Err(NotFound)),
        ("copy/new", Err(NotAFolder)),
        ("alias", Err(Exists)),
    ] {
        assert_eq!(files.make_dir(&dir.join(name)), expected, "make_dir {name} expecting {expected:?}");
    }
    assert_eq!(files.list(&dir.join("new")), Ok(vec![]), "make_dir new is empty");
    assert_eq!(files.make_dir_all(&dir.join("a/b/c")), Ok(()), "create missing parents");
    assert_eq!(
        files.list(&dir.join("a/b")),
        Ok(vec![DirEntry { name: "c".into(), kind: FileKind::Folder }]),
        "make_dir_all created a/b/c"
    );
    for (name, expected) in [
        ("a/b/c", Ok(())),
        ("alias", Ok(())),
        ("copy", Err(NotAFolder)),
        ("copy/child", Err(NotAFolder)),
    ] {
        assert_eq!(files.make_dir_all(&dir.join(name)), expected, "make_dir_all {name}");
    }
    assert_eq!(files.remove_entry(&dir.join("alias")), Ok(()), "unlink make scratch alias");
    assert_eq!(files.remove_temp_dir(&tmp), Ok(()), "remove make scratch");
}
