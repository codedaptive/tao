// codechi:test zut
//! Tests for header_path.rs: which lines are table headers, their key paths, and whether each is an array of tables.

use super::header_path::header_path;

#[test]
fn header_path_rows() {
    let rows: Vec<(&str, &str, Option<(Vec<&str>, bool)>)> = vec![
        ("array of tables", "[[rule]]", Some((vec!["rule"], true))),
        ("dotted table", "[rule.params]", Some((vec!["rule", "params"], false))),
        ("nested array of tables", "[[tool.ruff.x]]", Some((vec!["tool", "ruff", "x"], true))),
        ("spaced quoted", "  [ tool . \"ruff\" ]  \n", Some((vec!["tool", "ruff"], false))),
        ("trailing comment", "[a] # note", Some((vec!["a"], false))),
        ("array item inside a value", "  [\"a\"],", None),
        ("key line", "a = 1", None),
        ("blank", "", None),
    ];
    for (name, line, want) in rows {
        let want = want.map(|(path, array)| (path.iter().map(|key| key.to_string()).collect::<Vec<_>>(), array));
        assert_eq!(header_path(line), want, "{name}");
    }
}
