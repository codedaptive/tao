use ports::{FileError::{FolderUnreadable, Other}, Files};
use std::path::Path;

#[cfg(unix)]
pub(super) fn files_contract_locked(files: &impl Files, root: &Path) {
    let locked = root.join("hard/locked");
    let inside = locked.join("in.txt");
    let notes = root.join("notes.txt");
    let target = locked.join("x");

    assert_eq!(files.resolve_dir(&locked), Ok(locked.clone()), "resolve_dir hard/locked");
    let hard = root.join("hard");
    let before = files.list(&hard).unwrap_or_else(|e| panic!("list hard: {e}"));
    assert!(matches!(files.read_text(&inside), Err(Other(_))), "read_text locked/in.txt");
    assert!(matches!(files.read_bytes(&inside), Err(Other(_))), "read_bytes locked/in.txt");
    for (case, result) in [
        ("read_info", files.read_info(&inside)),
        ("read_link_info", files.read_link_info(&inside)),
    ] {
        assert!(matches!(result, Err(Other(_))), "{case} locked/in.txt: {result:?}");
    }
    for (case, result) in [
        ("resolve_file", files.resolve_file(&inside)),
        ("resolve_dir", files.resolve_dir(&inside)),
    ] {
        assert!(matches!(result, Err(Other(_))), "{case} locked/in.txt: {result:?}");
    }
    assert!(matches!(files.list(&locked.join("deep")), Err(Other(_))), "list hard/locked/deep");
    let missing = locked.join("missing.txt");
    for (case, result) in [
        ("read_text", files.read_text(&missing).map(drop)),
        ("read_bytes", files.read_bytes(&missing).map(drop)),
        ("read_info", files.read_info(&missing).map(drop)),
        ("read_link_info", files.read_link_info(&missing).map(drop)),
        ("resolve_file", files.resolve_file(&missing).map(drop)),
        ("resolve_dir", files.resolve_dir(&missing).map(drop)),
        ("remove_entry", files.remove_entry(&missing)),
        ("remove_temp_file", files.remove_temp_file(&missing).map(drop)),
    ] {
        assert!(matches!(result, Err(Other(_))), "{case} locked/missing.txt: {result:?}");
    }

    for (case, result) in [
        ("make_dir locked/new", files.make_dir(&locked.join("new"))),
        ("make_dir_all locked/new/x", files.make_dir_all(&locked.join("new/x"))),
        ("make_link into locked", files.make_link(&notes, &target)),
        ("copy_file from locked", files.copy_file(&inside, &root.join("copy.txt"))),
        ("copy_file into locked", files.copy_file(&notes, &target)),
        ("make_dir locked/deep", files.make_dir(&locked.join("deep"))),
        ("make_dir_all locked/deep", files.make_dir_all(&locked.join("deep"))),
        ("make_link locked/in.txt", files.make_link(&notes, &inside)),
        ("copy_file locked/in.txt", files.copy_file(&notes, &inside)),
    ] {
        assert!(matches!(result, Err(Other(_))), "{case}: {result:?}");
    }
    for (dir, name) in [(&locked, "new.txt"), (&inside, "x")] {
        let result = files.write_new_file(dir, name, b"x", None);
        assert!(matches!(result, Err(Other(_))), "write_new_file {dir:?} {name}: {result:?}");
    }
    assert_eq!(files.read_head(&inside, 100), None, "read_head locked/in.txt");
    assert_eq!(
        files.read_no_follow(root, &inside),
        Err(FolderUnreadable(root.join("hard/locked"))),
        "read_no_follow locked/in.txt"
    );

    for (case, result) in [
        ("remove_entry locked/in.txt", files.remove_entry(&inside)),
        ("remove_temp_file locked/in.txt", files.remove_temp_file(&inside)),
        ("remove_temp_dir locked/in.txt", files.remove_temp_dir(&inside)),
        ("remove_temp_dir locked", files.remove_temp_dir(&locked)),
    ] {
        assert!(matches!(result, Err(Other(_))), "{case}: {result:?}");
    }
    assert_eq!(files.list(&hard), Ok(before), "hard after locked refusals");
    assert_eq!(files.resolve_dir(&locked), Ok(locked), "locked after remove_temp_dir");
}
