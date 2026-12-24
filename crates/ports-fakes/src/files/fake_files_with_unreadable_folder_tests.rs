// codechi:test zut
use super::FakeFiles;
use ports::{FileError, Files};
use std::path::Path;

#[test]
fn locked_refusals_change_nothing() {
    #[cfg(windows)]
    let root = Path::new(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = Path::new("/fake/root");
    let notes = root.join("notes.txt");
    let locked = root.join("locked");
    let inside = locked.join("in.txt");
    let target = locked.join("x");
    let files = FakeFiles::new()
        .with_file(&notes, b"hello\n")
        .with_folder(&locked)
        .with_file(&inside, b"in\n")
        .with_folder(locked.join("deep"))
        .with_unreadable_folder(&locked);
    let before = files.tree.borrow().clone();
    for (case, result) in [
        ("write_new_file locked", files.write_new_file(&locked, "new.txt", b"x", None).map(drop)),
        ("write_new_file in.txt", files.write_new_file(&inside, "x", b"x", None).map(drop)),
        ("make_dir", files.make_dir(&locked.join("new"))),
        ("make_dir_all", files.make_dir_all(&locked.join("new/x"))),
        ("make_link", files.make_link(&notes, &target)),
        ("copy_file into locked", files.copy_file(&notes, &target)),
        ("copy_file from locked", files.copy_file(&inside, &root.join("copy.txt"))),
        ("remove_entry", files.remove_entry(&inside)),
        ("remove_temp_file", files.remove_temp_file(&inside)),
        ("remove_temp_dir in.txt", files.remove_temp_dir(&inside)),
        ("remove_temp_dir locked", files.remove_temp_dir(&locked)),
    ] {
        assert!(matches!(result, Err(FileError::Other(_))), "{case}: {result:?}");
    }
    assert_eq!(*files.tree.borrow(), before);
}
