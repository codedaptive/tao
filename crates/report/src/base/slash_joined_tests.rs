// codechi:test zut
use super::slash_joined;
use std::path::Path;

#[test]
fn joins_path_components_with_slashes() {
    for (name, path, expected) in [
        ("nested path", "src/module/file.rs", Some("src/module/file.rs")),
        ("single component", "file.rs", Some("file.rs")),
        ("leading dot is skipped", "./a", Some("a")),
        ("absolute path", "/etc/x", None),
        ("parent folder", "../x", None),
    ] {
        assert_eq!(slash_joined(Path::new(path)).as_deref(), expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn rejects_non_utf8_components() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    for bytes in [b"bad\xff.rs".as_slice(), b"bad\xff/a.rs"] {
        assert_eq!(slash_joined(Path::new(OsStr::from_bytes(bytes))), None, "{bytes:?}");
    }
}
