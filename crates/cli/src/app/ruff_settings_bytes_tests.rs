// codechi:test zut
//! Tests for ruff_settings_bytes.rs: candidate files' bytes given as literals, the counted bytes written out by hand.

use super::ruff_settings_bytes::ruff_settings_bytes;

#[test]
fn ruff_settings_bytes_counts_what_holds_ruff_settings() {
    let two_tables = "[project]\nname = \"x\"\n\n[tool.ruff]\nline-length = 88\n\n[tool.black]\nline-length = 100\n\n\
                      [tool.ruff.lint]\nselect = [\"E\"]\n";
    let rows: [(&str, &str, Option<&[u8]>, Option<&[u8]>); 9] = [
        ("ruff.toml whole", "ruff.toml", Some(b"line-length = 88\n"), Some(b"line-length = 88\n")),
        (".ruff.toml whole", "src/.ruff.toml", Some(b"[lint]\n"), Some(b"[lint]\n")),
        ("missing file", "ruff.toml", None, None),
        ("missing pyproject", "pyproject.toml", None, None),
        ("pyproject without ruff", "pyproject.toml", Some(b"[project]\nname = \"x\"\n"), None),
        ("pyproject: the ruff tables joined", "../pyproject.toml", Some(two_tables.as_bytes()),
         Some(b"[tool.ruff]\nline-length = 88\n\n[tool.ruff.lint]\nselect = [\"E\"]\n")),
        ("pyproject that does not parse: whole", "pyproject.toml", Some(b"[tool.ruff\n"), Some(b"[tool.ruff\n")),
        ("pyproject not UTF-8: whole", "pyproject.toml", Some(b"[tool.ruff]\n\xff\n"), Some(b"[tool.ruff]\n\xff\n")),
        ("a name only ending in pyproject.toml", "mypyproject.toml", Some(b"[project]\n"), Some(b"[project]\n")),
    ];
    for (name, path, bytes, expected) in rows {
        assert_eq!(ruff_settings_bytes(path, bytes.map(<[u8]>::to_vec)), expected.map(<[u8]>::to_vec), "{name}");
    }
}
