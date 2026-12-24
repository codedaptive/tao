// codechi:test zut
use super::is_eslint_file;
use std::path::Path;

#[test]
fn is_eslint_file_cases() {
    #[cfg(unix)]
    use std::os::unix::ffi::OsStrExt;
    let rows: &[(&std::ffi::OsStr, bool)] = &[
        ("a.js".as_ref(), true),
        ("a.mjs".as_ref(), true),
        ("a.cjs".as_ref(), true),
        ("a.jsx".as_ref(), true),
        ("a.ts".as_ref(), true),
        ("a.mts".as_ref(), true),
        ("a.cts".as_ref(), true),
        ("a.tsx".as_ref(), true),
        ("README.md".as_ref(), false),
        ("Makefile".as_ref(), false),
        ("a.JS".as_ref(), false),
        #[cfg(unix)]
        (std::ffi::OsStr::from_bytes(b"a.j\xff"), false),
    ];
    for &(file, expected) in rows {
        assert_eq!(is_eslint_file(Path::new(file)), expected, "{file:?}");
    }
}
