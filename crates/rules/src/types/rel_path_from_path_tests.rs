// codechi:test zut

use super::RelPath;
use std::path::Path;

#[test]
fn from_path_normalises_path_text() {
    for (path, expected) in [
        ("crates/core/src/a.rs", "crates/core/src/a.rs"),
        ("a\\b.rs", "a/b.rs"),
    ] {
        assert_eq!(RelPath::from_path(Path::new(path)).as_str(), expected, "{path}");
    }
}

#[cfg(unix)]
#[test]
fn from_path_replaces_invalid_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let path = Path::new(OsStr::from_bytes(b"a/\xFFb.rs"));
    let actual = RelPath::from_path(path);
    assert_eq!(actual.as_str(), "a/\u{FFFD}b.rs");
    assert_eq!(actual, RelPath::new(&path.to_string_lossy()));
}
