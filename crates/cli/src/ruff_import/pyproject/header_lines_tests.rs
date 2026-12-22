// codechi:test zit
//! Tests for header_lines.rs: which lines are headers, their key paths, and where their attached comments begin.

use super::header_line::HeaderLine;
use super::header_lines::header_lines;

fn header(start: usize, lead: usize, trimmed: &str, path: &[&str]) -> HeaderLine {
    HeaderLine { start, lead, trimmed: trimmed.into(), path: path.iter().map(|key| key.to_string()).collect() }
}

#[test]
fn header_lines_rows() {
    let rows: Vec<(&str, &str, Vec<HeaderLine>)> = vec![
        ("no table", "a = 1\n", vec![]),
        ("spaced quoted", "  [ tool . \"ruff\" ]  \n", vec![header(0, 0, "[ tool . \"ruff\" ]", &["tool", "ruff"])]),
        ("array of tables", "[[tool.ruff.x]]\n", vec![header(0, 0, "[[tool.ruff.x]]", &["tool", "ruff", "x"])]),
        ("trailing comment", "[a] # note\n", vec![header(0, 0, "[a] # note", &["a"])]),
        ("array line is not a header", "x = [\n  [1, 2],\n]\n[b]\n", vec![header(18, 18, "[b]", &["b"])]),
        (
            "comments directly above",
            "[a]\n# kept\n\n# one\n  # two\n[b]\n",
            vec![header(0, 0, "[a]", &["a"]), header(26, 12, "[b]", &["b"])],
        ),
        ("crlf", "[a]\r\nx = 1\r\n[b]\r\n", vec![header(0, 0, "[a]", &["a"]), header(12, 12, "[b]", &["b"])]),
    ];
    for (name, text, want) in rows {
        assert_eq!(header_lines(text), want, "{name}");
    }
}
