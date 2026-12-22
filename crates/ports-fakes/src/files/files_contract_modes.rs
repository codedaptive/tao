use ports::Files;

pub(super) fn files_contract_modes(files: &impl Files) {
    let dir = files.make_temp_dir("contract").unwrap_or_else(|e| panic!("mode scratch: {e}"));
    for (name, mode) in [("wide", 0o777), ("group", 0o640)] {
        let path = files.write_new_file(&dir, name, b"before", Some(mode))
            .unwrap_or_else(|e| panic!("write {name}: {e}"));
        assert_eq!(files.read_info(&path).map(|info| info.mode), Ok(Some(mode)), "exact mode for {name}");
    }
    let group = dir.join("group");
    let link = dir.join("to-group");
    assert_eq!(files.make_link(&group, &link), Ok(()), "link to group");
    assert_eq!(files.read_info(&link).map(|info| info.mode), Ok(Some(0o640)), "follow link");
    let own = files.read_link_info(&link).unwrap_or_else(|e| panic!("link info: {e}")).mode;
    assert!(own.is_some(), "link has its own mode");
    assert_ne!(own, Some(0o640), "link mode is not the target mode");
    let moved = dir.join("moved");
    assert_eq!(files.rename(&group, &moved), Ok(()), "rename group");
    assert_eq!(files.read_info(&moved).map(|info| info.mode), Ok(Some(0o640)), "rename keeps mode");
    assert_eq!(files.append(&moved, b"after"), Ok(()), "append to moved");
    assert_eq!(files.read_info(&moved).map(|info| info.mode), Ok(Some(0o640)), "append keeps mode");
    assert_eq!(files.remove_temp_dir(&dir), Ok(()), "remove mode scratch");
}
