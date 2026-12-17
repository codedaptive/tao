// codechi:test zit
use super::ruff_settings_after::ruff_settings_after;
use std::path::{Path, PathBuf};

#[test]
fn ruff_settings_after_rows() {
    let ruff: &[u8] = b"line-length = 88\n";
    let py_ruff: &[u8] = b"[tool.ruff]\nline-length = 100\n";
    let py_plain: &[u8] = b"[project]\nname = \"p\"\n";
    let rows: Vec<(&str, &str, Vec<(&str, &[u8])>, Vec<&str>, Vec<&str>)> = vec![
        ("later ruff.toml beside .ruff.toml", "/r/a/.ruff.toml", vec![("/r/a/ruff.toml", ruff)], vec![], vec!["/r/a/ruff.toml"]),
        ("earlier .ruff.toml beside ruff.toml", "/r/a/ruff.toml", vec![("/r/a/.ruff.toml", ruff)], vec![], vec![]),
        ("pyproject with tool.ruff beside ruff.toml", "/r/ruff.toml", vec![("/r/pyproject.toml", py_ruff)], vec![], vec!["/r/pyproject.toml"]),
        ("pyproject without tool.ruff beside ruff.toml", "/r/ruff.toml", vec![("/r/pyproject.toml", py_plain)], vec![], vec![]),
        ("unreadable pyproject beside ruff.toml", "/r/ruff.toml", vec![], vec!["/r/pyproject.toml"], vec!["/r/pyproject.toml"]),
        ("a file in a folder above", "/r/a/b/ruff.toml", vec![("/r/a/.ruff.toml", ruff)], vec![], vec!["/r/a/.ruff.toml"]),
        ("a file above the top", "/r/a/ruff.toml", vec![("/ruff.toml", ruff)], vec![], vec![]),
        ("found at the top, nothing else", "/r/pyproject.toml", vec![], vec![], vec![]),
        ("found outside the top", "/elsewhere/ruff.toml", vec![("/elsewhere/pyproject.toml", py_ruff)], vec![], vec![]),
        (
            "several, in search order",
            "/r/a/b/.ruff.toml",
            vec![("/r/a/b/pyproject.toml", py_ruff), ("/r/a/b/ruff.toml", ruff), ("/r/pyproject.toml", py_ruff), ("/r/.ruff.toml", ruff)],
            vec!["/r/a/ruff.toml"],
            vec!["/r/a/b/ruff.toml", "/r/a/b/pyproject.toml", "/r/a/ruff.toml", "/r/.ruff.toml", "/r/pyproject.toml"],
        ),
    ];
    for (name, found, files, unreadable, want) in rows {
        let read = |path: &Path| {
            if unreadable.iter().any(|each| path == Path::new(each)) {
                return Err("Permission denied".to_string());
            }
            Ok(files.iter().find(|(each, _)| path == Path::new(each)).map(|(_, bytes)| bytes.to_vec()))
        };
        let want: Vec<PathBuf> = want.iter().map(PathBuf::from).collect();
        assert_eq!(ruff_settings_after(Path::new(found), Path::new("/r"), &read), want, "{name}");
    }
}
