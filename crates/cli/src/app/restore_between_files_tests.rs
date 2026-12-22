// codechi:test zut
use super::restore_between_files::restore_between_files;
use std::path::{Path, PathBuf};

#[test]
fn restore_between_files_rows() {
    let read = |_: &Path| Ok(Some(b"[tool.ruff]\n".to_vec()));
    for (name, rules, settings, want) in [
        ("bare rule file and bare settings file are both in .", "tao.toml", "ruff.toml", vec![]),
        ("bare rule file, settings elsewhere", "tao.toml", "/p/ruff.toml", vec![]),
        (
            "rule file one folder below the settings",
            "/p/a/tao.toml",
            "/p/ruff.toml",
            vec!["/p/a/.ruff.toml", "/p/a/ruff.toml", "/p/a/pyproject.toml"],
        ),
        ("rule file at the root", "/tao.toml", "/ruff.toml", vec![]),
    ] {
        assert_eq!(
            restore_between_files(rules, settings, &read).into_iter().map(PathBuf::from).collect::<Vec<_>>(),
            want.into_iter().map(PathBuf::from).collect::<Vec<_>>(),
            "{name}"
        );
    }
}
