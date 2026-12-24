// codechi:test zut

use super::severity_value::severity_value;
use crate::{Problem, Severity};
use toml::de::DeTable;

/// `severity_value` on the whole of `text` as one table.
fn read(text: &str) -> (Option<Severity>, Vec<Problem>) {
    let doc = DeTable::parse(text).unwrap();
    let mut out = Vec::new();
    (severity_value(text, doc.get_ref(), &mut out), out)
}

#[test]
fn an_absent_severity_is_error() {
    let (severity, out) = read("id = \"r\"\n");
    assert_eq!(severity, Some(Severity::Error));
    assert_eq!(out, vec![]);
}

#[test]
fn a_named_severity_is_read() {
    let rows = [
        ("severity = \"error\"\n", Severity::Error),
        ("severity = \"warning\"\n", Severity::Warning),
        ("severity = \"watch\"\n", Severity::Watch),
    ];
    for (text, expected) in rows {
        assert_eq!(read(text), (Some(expected), vec![]), "{text:?}");
    }
}

#[test]
fn an_unknown_severity_is_none_with_a_problem_at_the_value() {
    for (label, text, line, what, fix) in [
        (
            "unknown name",
            "id = \"r\"\nseverity = \"fatal\"\n",
            2,
            "unknown severity \"fatal\"",
            "Use \"error\", \"warning\" or \"watch\".",
        ),
        (
            "non-string",
            "severity = 7",
            1,
            "`severity` must be a string, not integer",
            "Write `severity` as a string.",
        ),
    ] {
        let (severity, out) = read(text);
        assert_eq!(severity, None, "{label}");
        assert_eq!(out, vec![Problem { line, col: 12, what: what.into(), fix: fix.into() }], "{label}");
    }
}
