use ports::{DirEntry, FileError::*, FileInfo, FileKind, Files};
use std::path::{Path, PathBuf};

pub(super) fn files_contract_links(files: &impl Files, root: &Path) {
    let tmp = files.make_temp_dir("contract").unwrap_or_else(|e| panic!("links scratch: {e}"));
    let dir = files.resolve_dir(&tmp).unwrap_or_else(|e| panic!("resolve links scratch: {e}"));
    let notes = root.join("notes.txt");
    let sub = root.join("sub");
    for (target, name, expected) in [
        (PathBuf::from("relative"), "bad", Err(Outside)),
        (root.join("missing"), "bad", Err(NotFound)),
        (notes.clone(), "file-link", Ok(())),
        (sub.clone(), "folder-link", Ok(())),
        (notes.clone(), "folder-link", Err(Exists)),
        (sub.clone(), "missing/link", Err(NotFound)),
    ] {
        assert_eq!(files.make_link(&target, &dir.join(name)), expected, "make_link {name} to {target:?}");
    }
    assert_eq!(files.read_link_info(&dir.join("bad")), Err(NotFound), "invalid target left no link");
    let file = dir.join("file-link");
    let folder = dir.join("folder-link");
    let inner = DirEntry { name: "inner.txt".into(), kind: FileKind::File };
    assert_eq!(files.read_bytes(&file), Ok(b"hello\n".to_vec()), "read file link");
    let plain = FileInfo { kind: FileKind::File, len: 6 };
    let link = FileInfo { kind: FileKind::Link, len: 0 };
    for (path, entry, target) in [
        (&file, if cfg!(windows) { plain } else { link }, plain),
        (&folder, link, FileInfo { kind: FileKind::Folder, len: 0 }),
    ] {
        assert_eq!(files.read_link_info(path), Ok(entry), "read_link_info {path:?}");
        assert_eq!(files.read_info(path), Ok(target), "read_info {path:?}");
    }
    assert_eq!(files.list(&folder), Ok(vec![inner.clone()]), "list through folder link");

    assert_eq!(files.make_dir(&dir.join("empty")), Ok(()), "create empty folder");
    assert_eq!(files.make_dir(&dir.join("full")), Ok(()), "create full folder");
    assert_eq!(files.copy_file(&notes, &dir.join("full/item")), Ok(()), "populate full folder");
    assert!(matches!(files.remove_entry(&dir.join("full")), Err(Other(_))), "reject nonempty folder");
    assert_eq!(
        files.list(&dir.join("full")),
        Ok(vec![DirEntry { name: "item".into(), kind: FileKind::File }]),
        "nonempty folder retained its file"
    );
    for name in ["folder-link", "file-link", "full/item", "empty"] {
        let path = dir.join(name);
        assert_eq!(files.remove_entry(&path), Ok(()), "remove_entry {name}");
        assert_eq!(files.read_link_info(&path), Err(NotFound), "removed {name}");
    }
    assert_eq!(files.remove_entry(&dir.join("missing")), Err(NotFound), "remove_entry missing");
    assert_eq!(files.list(&sub), Ok(vec![inner]), "folder target intact");
    assert_eq!(files.read_bytes(&notes), Ok(b"hello\n".to_vec()), "file target intact");
    assert_eq!(files.remove_temp_dir(&tmp), Ok(()), "remove links scratch");
}
