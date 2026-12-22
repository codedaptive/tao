// codechi:test zut
//! Unit test for is_python_source.rs: a `.py` or `.pyi` file is a source; other extensions, upper case and no extension
//! are not.

use super::is_python_source;
use std::path::Path;

#[test]
fn is_python_source_cases() {
    let rows = [
        ("py", "pkg/a.py", true),
        ("pyi stub", "pkg/a.pyi", true),
        ("compiled", "a.pyc", false),
        ("upper case", "a.PY", false),
        ("another extension after", "a.py.txt", false),
        ("no extension", "py", false),
        ("another language", "a.rs", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(is_python_source(Path::new(path)), expected, "{label}");
    }
}
