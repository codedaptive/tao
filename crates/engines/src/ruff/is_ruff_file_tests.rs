// codechi:test zut
use super::is_ruff_file;
use std::path::Path;

#[test]
fn is_ruff_file_cases() {
    let rows = [
        ("python", "a.py", true),
        ("a stub", "x/b.pyi", true),
        ("a notebook", "c.ipynb", true),
        ("the project file", "pyproject.toml", true),
        ("the project file in a subfolder", "sub/pyproject.toml", true),
        ("text", "d.txt", false),
        ("a windowed script", "e.pyw", false),
        ("a backup of the project file", "pyproject.toml.bak", false),
        ("the project file in another case", "Pyproject.toml", false),
        ("extensionless", "script", false),
    ];
    let mut failed = Vec::new();
    for (label, path, expected) in rows {
        if is_ruff_file(Path::new(path)) != expected { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
