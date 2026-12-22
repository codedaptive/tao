// codechi:test zut
use super::ruff_table_or_unreadable::ruff_table_or_unreadable;

#[test]
fn ruff_table_or_unreadable_rows() {
    let rows: [(&str, &[u8], bool); 5] = [
        ("a tool.ruff table", b"[tool.ruff]\nline-length = 100\n", true),
        ("[project] only", b"[project]\nname = \"p\"\n", false),
        ("not UTF-8", b"[tool.ruff]\nline-length = \xff\n", true),
        ("not TOML", b"[tool.ruff\n", true),
        ("tool.ruff not a table", b"[tool]\nruff = 1\n", false),
    ];
    for (name, bytes, want) in rows {
        assert_eq!(ruff_table_or_unreadable(bytes), want, "{name}");
    }
}
