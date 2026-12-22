// codechi:test zit
//! Tests for app/ruff_settings_search.rs: which file the search finds, from literal files keyed by their path relative
//! to the top behind the read closure; no read goes above the top.

use super::ruff_settings_search::ruff_settings_search;
use std::path::{Path, PathBuf};

type Files = &'static [(&'static str, &'static [u8])];

#[test]
fn ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top() {
    const PY_RUFF: &[u8] = b"[project]\nname = \"p\"\n[tool.ruff]\nline-length = 100\n";
    const PY_BLACK: &[u8] = b"[tool.black]\nline-length = 1\n";
    let rows: Vec<(&str, &str, Files, Option<(&str, usize, &[u8])>)> = vec![
        ("ruff.toml in the folder", "src", &[("src/ruff.toml", b"a")], Some(("src/ruff.toml", 0, b"a"))),
        (
            ".ruff.toml before ruff.toml and pyproject.toml",
            ".",
            &[("pyproject.toml", PY_RUFF), ("ruff.toml", b"r"), (".ruff.toml", b"d")],
            Some((".ruff.toml", 0, b"d")),
        ),
        (
            "ruff.toml before pyproject.toml",
            "",
            &[("pyproject.toml", PY_RUFF), ("ruff.toml", b"r")],
            Some(("ruff.toml", 0, b"r")),
        ),
        ("pyproject.toml with a tool.ruff table", ".", &[("pyproject.toml", PY_RUFF)], Some(("pyproject.toml", 0, PY_RUFF))),
        (
            "pyproject.toml without tool.ruff is skipped for the folder above",
            "src",
            &[("src/pyproject.toml", PY_BLACK), ("ruff.toml", b"a")],
            Some(("ruff.toml", 1, b"a")),
        ),
        (
            "pyproject.toml whose tool.ruff is not a table is skipped",
            ".",
            &[("pyproject.toml", b"tool = { ruff = 1 }\n")],
            None,
        ),
        (
            "a parent folder under the top is found",
            "src/app",
            &[("src/ruff.toml", b"s"), ("ruff.toml", b"t")],
            Some(("src/ruff.toml", 1, b"s")),
        ),
        ("the top from two folders down", "src/app", &[("ruff.toml", b"t")], Some(("ruff.toml", 2, b"t"))),
        ("never above the top: nothing at or under it", "src", &[("../ruff.toml", b"x")], None),
        (
            "a pyproject.toml that is not TOML stops the search",
            "src",
            &[("src/pyproject.toml", b"[tool.ruff\n"), ("ruff.toml", b"a")],
            Some(("src/pyproject.toml", 0, b"[tool.ruff\n")),
        ),
        (
            "a pyproject.toml that is not UTF-8 stops the search",
            ".",
            &[("pyproject.toml", b"x = \xff\n")],
            Some(("pyproject.toml", 0, b"x = \xff\n")),
        ),
    ];
    for (name, folder, files, want) in rows {
        let read = |path: &Path| -> Result<Option<Vec<u8>>, String> {
            assert!(!path.starts_with(".."), "{name}: read above the top: {}", path.display());
            Ok(files.iter().find(|(p, _)| Path::new(p) == path).map(|(_, bytes)| bytes.to_vec()))
        };
        let got = ruff_settings_search(Path::new(folder), &read).expect("the read never fails");
        let want = want.map(|(file, up, bytes)| (PathBuf::from(file), up, bytes.to_vec()));
        assert_eq!(got, want, "{name}");
    }
}

#[test]
fn ruff_settings_search_ends_at_the_reads_error() {
    let read = |_: &Path| -> Result<Option<Vec<u8>>, String> { Err("no blob".to_string()) };
    assert_eq!(ruff_settings_search(Path::new("src"), &read), Err("no blob".to_string()));
}
