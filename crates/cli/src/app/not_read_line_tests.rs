// codechi:test zut
use super::not_read_line::not_read_line;
use super::RuffNotRead;

#[test]
fn not_read_line_rows() {
    let found = |completed, unread: &[&str], passed: &[&str]| RuffNotRead {
        completed,
        unread: unread.iter().map(|p| p.to_string()).collect(),
        passed: passed.iter().map(|p| p.to_string()).collect(),
    };
    let rows: [(&str, RuffNotRead, Option<&str>); 7] = [
        ("none completed", found(false, &["sub/ruff.toml"], &[]), None),
        ("none completed with config", found(false, &["sub/ruff.toml"], &["pyproject.toml"]), None),
        ("nothing unread", found(true, &[], &["pyproject.toml"]), None),
        (
            "one unread, one passed",
            found(true, &["sub/ruff.toml"], &["pyproject.toml"]),
            Some("cctao: warning: ruff settings not read: sub/ruff.toml (ruff reads only pyproject.toml under --config)"),
        ),
        (
            "two unread",
            found(true, &["a/ruff.toml", "b/.ruff.toml"], &["ruff.toml"]),
            Some("cctao: warning: ruff settings not read: a/ruff.toml, b/.ruff.toml (ruff reads only ruff.toml under --config)"),
        ),
        (
            "two passed: a rule with its own config",
            found(true, &["sub/pyproject.toml"], &["pyproject.toml", "lint/strict.toml"]),
            Some("cctao: warning: ruff settings not read: sub/pyproject.toml (ruff reads only pyproject.toml, lint/strict.toml under --config)"),
        ),
        (
            "none passed",
            found(true, &["sub/ruff.toml"], &[]),
            Some("cctao: warning: ruff settings not read: sub/ruff.toml (ruff runs with --isolated)"),
        ),
    ];
    for (name, found, expected) in rows {
        assert_eq!(not_read_line(&found).as_deref(), expected, "{name}");
    }
}
