use super::{FilesScenario, ScenarioEntry};
use super::files_contract_write::files_contract_write;
use ports::{DirEntry, FileError::*, FileKind, Files};
use std::path::{Path, PathBuf};

pub fn files_contract<F: Files>(reparse_real: bool, make: impl FnOnce(&FilesScenario) -> (F, PathBuf)) {
    let (files, root) = make(&FilesScenario {
        entries: vec![
            ("notes.txt".into(), ScenarioEntry::File(b"hello\n".to_vec())),
            ("bin.dat".into(), ScenarioEntry::File(vec![0xff, 0xfe, 0x00])),
            ("sub".into(), ScenarioEntry::Folder),
            ("sub/inner.txt".into(), ScenarioEntry::File(b"inner\n".to_vec())),
            ("link".into(), ScenarioEntry::Link("notes.txt".into())),
            ("dangling".into(), ScenarioEntry::Link("gone".into())),
            ("sub-link".into(), ScenarioEntry::Link("sub".into())),
            ("junction".into(), ScenarioEntry::Link("sub".into())),
            ("hard".into(), ScenarioEntry::Folder),
            ("hard/one.txt".into(), ScenarioEntry::File(b"one\n".to_vec())),
            ("hard/locked".into(), ScenarioEntry::Folder),
            ("hard/locked/in.txt".into(), ScenarioEntry::File(b"in\n".to_vec())),
            ("hard/locked/deep".into(), ScenarioEntry::Folder),
        ],
        hard_links: vec![("hard/two.txt".into(), "hard/one.txt".into())],
        unreadable_folders: vec!["hard/locked".into()],
        fifos: vec!["hard/pipe".into()],
        reparse_points: vec!["link".into(), "dangling".into(), "sub-link".into(), "junction".into()],
        junctions: vec!["junction".into()],
    });
    assert!(
        root.is_absolute(),
        "the maker must hand back an absolute folder"
    );
    for (name, expected) in [
        ("notes.txt", Ok("hello\n".into())),
        ("link", Ok("hello\n".into())),
        ("bin.dat", Err(NotText)),
        ("sub", Err(NotAFile)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_text(&root.join(name)), expected, "read_text {name}");
    }
    for (name, max, expected) in [
        ("notes.txt", 3, Some(b"hel".to_vec())),
        ("notes.txt", 100, Some(b"hello\n".to_vec())),
        ("link", 100, None),
        ("sub-link/inner.txt", 3, Some(b"inn".to_vec())),
        ("sub", 100, None),
        ("missing.txt", 100, None),
    ] {
        assert_eq!(files.read_head(&root.join(name), max), expected, "read_head {name} {max}");
    }
    for (name, expected) in [
        ("notes.txt", Ok(b"hello\n".to_vec())),
        ("sub/inner.txt", Ok(b"inner\n".to_vec())),
        ("link", Err(Link)),
        ("sub-link/inner.txt", Err(Link)),
        ("notes.txt/inner.txt", Err(Link)),
        ("sub", Err(NotAFile)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(files.read_no_follow(&root, &root.join(name)), expected, "read_no_follow {name}");
    }
    let sub = root.join("sub");
    let notes = root.join("notes.txt");
    assert_eq!(files.read_no_follow(&sub, &notes), Err(Outside), "read_no_follow outside sub");
    let mut up = root.clone().into_os_string();
    for part in ["sub", "..", "notes.txt"] {
        up.push(std::path::MAIN_SEPARATOR_STR);
        up.push(part);
    }
    assert_eq!(files.read_no_follow(&root, Path::new(&up)), Err(Outside));

    let entry = |name: &str, kind| DirEntry { name: name.into(), kind };
    assert_eq!(
        files.list(&root),
        Ok(vec![
            entry("bin.dat", FileKind::File),
            entry("dangling", FileKind::Link),
            entry("hard", FileKind::Folder),
            entry("junction", FileKind::Link),
            entry("link", FileKind::Link),
            entry("notes.txt", FileKind::File),
            entry("sub", FileKind::Folder),
            entry("sub-link", FileKind::Link),
        ]),
        "list root sorted without following links"
    );
    assert_eq!(files.list(&sub), Ok(vec![entry("inner.txt", FileKind::File)]), "list sub");
    assert_eq!(files.list(&notes), Err(NotAFolder), "list notes.txt");
    assert_eq!(files.list(&root.join("missing")), Err(NotFound), "list missing");
    #[cfg(unix)]
    assert!(matches!(files.list(&root.join("hard/locked")), Err(Other(_))), "list hard/locked unreadable");
    #[cfg(unix)]
    super::files_contract_locked::files_contract_locked(&files, &root);
    assert_eq!(files.resolve_dir(&root), Ok(root.clone()), "resolve_dir root");
    let resolved = files.resolve_dir(&root.join("sub-link"));
    assert_eq!(resolved, files.resolve_dir(&sub), "resolve_dir sub-link matches sub");
    assert_eq!(resolved, Ok(sub), "resolve_dir sub-link absolute target");
    assert_eq!(files.resolve_dir(&notes), Err(NotAFolder), "resolve_dir notes.txt");
    assert_eq!(files.resolve_dir(&root.join("missing")), Err(NotFound), "resolve_dir missing");

    let a = created(files.make_temp_dir("contract"), "make_temp_dir a");
    let b = created(files.make_temp_dir("contract"), "make_temp_dir b");
    assert_ne!(a, b, "make_temp_dir distinct");
    assert!(name_of(&a).starts_with("cctao-contract-"), "make_temp_dir a prefix");
    assert!(name_of(&b).starts_with("cctao-contract-"), "make_temp_dir b prefix");
    assert_eq!(files.list(&a), Ok(vec![]), "make_temp_dir empty");
    assert_eq!(files.remove_temp_dir(&a), Ok(()), "remove_temp_dir a");
    assert_eq!(files.list(&a), Err(NotFound), "list removed a");
    assert_eq!(files.remove_temp_dir(&a), Err(NotFound), "remove_temp_dir a twice");
    assert_eq!(files.remove_temp_dir(&b), Ok(()), "remove_temp_dir b");

    let dir = created(files.make_temp_dir("contract"), "make_temp_dir for write_new_file");
    files_contract_write(&files, &root, &dir);
    super::files_contract_read::files_contract_read(&files, &root, reparse_real);
    #[cfg(unix)]
    super::files_contract_identity::files_contract_identity(&files, &root);
    #[cfg(unix)]
    super::files_contract_modes::files_contract_modes(&files);
    super::files_contract_still_linked::files_contract_still_linked(&files, &root);
    super::files_contract_single_link::files_contract_single_link(&files, &root);
    super::files_contract_make::files_contract_make(&files, &root);
    super::files_contract_links::files_contract_links(&files, &root);
    super::files_contract_trailing::files_contract_trailing(&files, &root);
    super::files_contract_rename_append::files_contract_rename_append(&files, &root);

    let f = created(files.make_temp_file("contract", "txt", b"abc"), "make_temp_file f");
    let g = created(files.make_temp_file("contract", "txt", b"abc"), "make_temp_file g");
    assert_ne!(f, g, "make_temp_file distinct");
    assert!(name_of(&f).starts_with("cctao-contract-"), "make_temp_file f prefix");
    assert!(name_of(&f).ends_with(".txt"), "make_temp_file f extension");
    assert_eq!(files.read_text(&f), Ok("abc".into()), "make_temp_file f contents");
    assert_eq!(files.remove_temp_file(&f), Ok(()), "remove_temp_file f");
    assert_eq!(files.read_text(&f), Err(NotFound), "read_text removed f");
    assert_eq!(files.remove_temp_file(&f), Err(NotFound), "remove_temp_file f twice");
    assert_eq!(files.remove_temp_file(&g), Ok(()), "remove_temp_file g");
}

fn created(result: Result<PathBuf, ports::FileError>, case: &str) -> PathBuf {
    result.unwrap_or_else(|error| panic!("{case}: {error}"))
}

fn name_of(path: &Path) -> &str {
    path.file_name().and_then(|s| s.to_str()).unwrap_or_default()
}
