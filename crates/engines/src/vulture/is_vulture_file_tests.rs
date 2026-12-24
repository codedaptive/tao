// codechi:test zut
//! ZUT for is_vulture_file.rs: vulture's default file set is the `.py` files only.

use super::is_vulture_file;
use std::path::Path;

#[test]
fn is_vulture_file_cases() {
    let rows = [
        ("python", "a.py", true),
        ("a stub", "b.pyi", false),
        ("a notebook", "c.ipynb", false),
        ("no extension", "a", false),
        ("upper case", "B.PY", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_vulture_file(Path::new(path)), expected, "{label}");
    }
}
