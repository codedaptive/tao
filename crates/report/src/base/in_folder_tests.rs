// codechi:test zut
use super::in_folder;
use std::path::Path;

#[test]
fn makes_path_relative_to_folder() {
    for (name, folder, path, expected) in [
        ("inside folder", "crates/report", "crates/report/src/lib.rs", Some("src/lib.rs")),
        ("outside folder", "crates/report", "crates/rules/src/lib.rs", None),
        ("empty folder is top", "", "src/lib.rs", Some("src/lib.rs")),
        ("dot folder is top", ".", "src/lib.rs", Some("src/lib.rs")),
    ] {
        assert_eq!(in_folder(Path::new(folder), Path::new(path)).as_deref(), expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn rejects_non_utf8_components_inside_folder() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    for bytes in [b"src/bad\xff.rs".as_slice(), b"src/bad\xff/a.rs"] {
        assert_eq!(in_folder(Path::new("src"), Path::new(OsStr::from_bytes(bytes))), None, "{bytes:?}");
    }
}
