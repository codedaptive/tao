// codechi:test zut
use super::FakeFiles;
use ports::Files;
use std::path::Path;

#[test]
fn reparse_point_follows_the_selected_entry() {
    #[cfg(windows)]
    let root = Path::new(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = Path::new("/fake/root");

    for (case, entry, marked, own, target) in [
        ("marked file", "t", Some("t"), true, true),
        ("marked link", "l", Some("l"), true, false),
        ("marked target", "l", Some("t"), false, true),
        ("unmarked file", "t", None, false, false),
    ] {
        let mut files = FakeFiles::new()
            .with_file(root.join("t"), b"data")
            .with_link(root.join("l"), "t");
        if let Some(path) = marked {
            files = files.with_reparse_point(root.join(path));
        }
        assert_eq!(files.read_link_info(&root.join(entry)).map(|info| info.reparse_point), Ok(own), "{case}: entry");
        assert_eq!(files.read_info(&root.join(entry)).map(|info| info.reparse_point), Ok(target), "{case}: target");
    }
}

#[test]
fn reparse_point_rename_keeps_mark_on_entry() {
    #[cfg(windows)]
    let root = Path::new(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = Path::new("/fake/root");

    let files = FakeFiles::new()
        .with_file(root.join("a"), b"data")
        .with_reparse_point(root.join("a"));
    assert_eq!(files.rename(&root.join("a"), &root.join("b")), Ok(()));
    assert_eq!(files.read_link_info(&root.join("b")).map(|info| info.reparse_point), Ok(true));
}

#[test]
fn reparse_point_rename_over_marked_link_clears_mark() {
    #[cfg(windows)]
    let root = Path::new(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = Path::new("/fake/root");

    let files = FakeFiles::new()
        .with_file(root.join("t"), b"target")
        .with_link(root.join("l"), "t")
        .with_file(root.join("p"), b"plain")
        .with_reparse_point(root.join("l"));
    assert_eq!(files.rename(&root.join("p"), &root.join("l")), Ok(()));
    assert_eq!(files.read_link_info(&root.join("l")).map(|info| info.reparse_point), Ok(false));
}

#[test]
fn reparse_point_remove_then_make_clears_mark() {
    #[cfg(windows)]
    let root = Path::new(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = Path::new("/fake/root");

    let files = FakeFiles::new()
        .with_file(root.join("a"), b"data")
        .with_reparse_point(root.join("a"));
    assert_eq!(files.remove_entry(&root.join("a")), Ok(()));
    assert_eq!(files.write_new_file(root, "a", b"x", None), Ok(root.join("a")));
    assert_eq!(files.read_link_info(&root.join("a")).map(|info| info.reparse_point), Ok(false));
}

#[test]
fn reparse_point_mark_before_entry_is_dropped_on_creation() {
    #[cfg(windows)]
    let root = Path::new(r"C:\fake\root");
    #[cfg(not(windows))]
    let root = Path::new("/fake/root");

    let mut failures = Vec::new();
    for case in ["write_new_file", "make_dir", "append", "with_file"] {
        let result = std::panic::catch_unwind(|| {
            let name = "a";
            let path = root.join(name);
            let mut files = FakeFiles::new().with_folder(root).with_reparse_point(&path);
            let created = match case {
                "write_new_file" => files.write_new_file(root, name, b"x", None).map(|_| ()),
                "make_dir" => files.make_dir(&path),
                "append" => files.append(&path, b"x"),
                "with_file" => {
                    files = files.with_file(&path, b"x");
                    Ok(())
                }
                _ => unreachable!(),
            };
            assert_eq!(created, Ok(()), "{case}: creation");
            assert_eq!(files.read_link_info(&path).map(|info| info.reparse_point), Ok(false), "{case}: reparse point");
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
