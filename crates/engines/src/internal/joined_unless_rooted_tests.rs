// codechi:test zut
use crate::joined_unless_rooted::joined_unless_rooted;
use std::path::Path;

#[test]
fn joined_unless_rooted_keeps_rooted_text() {
    let rows = [
        ("relative", "/repo/pkg", "a/b/c.txt", if cfg!(windows) {
            "/repo/pkg\\a\\b\\c.txt"
        } else {
            "/repo/pkg/a/b/c.txt"
        }),
        ("rooted", "/repo/pkg", "/abs/x", "/abs/x"),
    ];
    let mut failed = Vec::new();
    for (name, base, slashed, expected) in rows {
        if joined_unless_rooted(Path::new(base), slashed).to_str() != Some(expected) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
