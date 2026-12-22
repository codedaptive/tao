use ports::Files;
use std::path::Path;

pub(super) fn files_contract_identity(files: &impl Files, root: &Path) {
    let identity = |path: &Path| {
        files.read_info(path).unwrap_or_else(|e| panic!("read_info {path:?}: {e}"))
            .identity.unwrap_or_else(|| panic!("missing identity {path:?}"))
    };
    for (first, second, same) in [
        ("notes.txt", "notes.txt", true),
        ("notes.txt", "bin.dat", false),
        ("hard/one.txt", "hard/two.txt", true),
    ] {
        assert_eq!(identity(&root.join(first)) == identity(&root.join(second)), same, "{first} vs {second}");
    }
    let link = root.join("link");
    let info = files.read_link_info(&link).unwrap_or_else(|e| panic!("link info: {e}"));
    assert!(info.identity.is_some());
    assert_ne!(info.identity, Some(identity(&link)));

    let dir = files.make_temp_dir("contract").unwrap_or_else(|e| panic!("identity scratch: {e}"));
    let from = dir.join("from");
    let to = dir.join("to");
    assert_eq!(files.write_new_file(&dir, "from", b"before", None), Ok(from.clone()));
    assert_eq!(files.write_new_file(&dir, "to", b"replace", None), Ok(to.clone()));
    let original = identity(&from);
    assert_ne!(identity(&to), original);
    assert_eq!(files.rename(&from, &to), Ok(()));
    assert_eq!(identity(&to), original, "rename keeps identity");
    assert_eq!(files.append(&to, b"after"), Ok(()));
    assert_eq!(identity(&to), original, "append keeps identity");
    assert_eq!(files.remove_temp_dir(&dir), Ok(()));
}
