// codechi:test zut

use super::parse_pylint;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use std::path::Path;

const DIR: &str = "/work/project/py";

#[test]
fn parse_pylint_reads_the_checks_messages() {
    let c0121 = || Hit {
        path: RelPath::new("example.py"),
        line: Some(3),
        col: Some(4),
        what: "Comparison 'value == None' should be 'value is None'".to_string(),
    };
    let no_files = "pylint printed no JSON findings: No files to lint: exiting.\n".to_string();
    let invalid = format!("{}{}tail", "a".repeat(150), "é".repeat(50));
    let rows: [(&str, i32, &[u8], &str, &str, Result<Vec<Hit>, ParseError>); 9] = [
        ("first 200 bytes of invalid output", 0, invalid.as_bytes(), "C0121", DIR,
            Err(ParseError { why: format!("pylint printed no JSON findings: {}{}", "a".repeat(150), "é".repeat(25)) })),
        ("null line and column", 16,
            br#"{"messages":[{"messageId":"C0121","path":"example.py","line":null,"column":null,"message":"bad comparison"}]}"#,
            "C0121", DIR, Ok(vec![Hit { path: RelPath::new("example.py"), line: None, col: None, what: "bad comparison".into() }])),
        ("one-based column exceeds u32", 16,
            br#"{"messages":[{"messageId":"C0121","path":"example.py","line":3,"column":4294967295,"message":"bad comparison"}]}"#,
            "C0121", DIR, Ok(vec![Hit { path: RelPath::new("example.py"), line: Some(3), col: None, what: "bad comparison".into() }])),
        ("the C0121 fixture", 16, include_bytes!("fixtures/c0121.json"), "C0121", DIR, Ok(vec![c0121()])),
        ("a check matching nothing", 16, include_bytes!("fixtures/c0121.json"), "C0123", DIR, Ok(vec![])),
        ("the clean fixture", 0, include_bytes!("fixtures/clean.json"), "C0121", DIR, Ok(vec![])),
        ("a Command line W0012 is no hit", 0, include_bytes!("fixtures/unknown_id.json"), "W0012", DIR, Ok(vec![])),
        ("a file outside the folder", 16, include_bytes!("fixtures/c0121.json"), "C0121", "/work/project/py/sub", Ok(vec![])),
        ("the no-files text", 32, b"No files to lint: exiting.\n", "C0121", DIR, Err(ParseError { why: no_files })),
    ];
    let mut failures = Vec::new();
    for (name, code, stdout, check, folder, want) in rows {
        let out = Output { code: Some(code), stdout: stdout.to_vec(), stderr: Vec::new() };
        let got = parse_pylint(&out, check, Path::new(DIR), Path::new(folder));
        if got != want {
            failures.push(format!("{name}: got {got:?}, wanted {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
