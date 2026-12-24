// codechi:test zut

use super::unknown_code;
use procio::Output;

#[test]
fn unknown_code_cases() {
    let one = "mypy: error: Invalid error code(s): nonsense-code\nFound 1 error in 1 file (errors prevented further checking)\n";
    let two = "mypy: error: Invalid error code(s): nonsense-code, other-bad\n";
    let rows: [(&str, &str, &str, Option<&str>); 8] = [
        ("the one code", one, "nonsense-code", Some("mypy: error: Invalid error code(s): nonsense-code")),
        ("the second of two, trimmed", two, "other-bad", Some("mypy: error: Invalid error code(s): nonsense-code, other-bad")),
        ("trim returned line", "  mypy: error: Invalid error code(s): bad \t\n", "bad", Some("mypy: error: Invalid error code(s): bad")),
        ("first match", "one: Invalid error code(s): bad\ntwo: Invalid error code(s): bad\n", "bad", Some("one: Invalid error code(s): bad")),
        ("another code", one, "arg-type", None),
        ("a code the listed one starts with", one, "nonsense", None),
        ("stderr without the words", "a.py: error: something else\n", "nonsense-code", None),
        ("empty stderr", "", "nonsense-code", None),
    ];
    for (label, stderr, check, expected) in rows {
        let out = Output { code: Some(2), stdout: Vec::new(), stderr: stderr.as_bytes().to_vec() };
        assert_eq!(unknown_code(&out, check).as_deref(), expected, "{label}");
    }
}
