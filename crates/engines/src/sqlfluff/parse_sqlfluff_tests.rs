// codechi:test zut
//! ZUT for parse_sqlfluff.rs: real sqlfluff 4.5.0 reports (fixtures/, made as fixtures/fixtures.txt records, each run
//! in its own folder, here `/w`, and each row's Output built with that run's exit code) read into hits, and the
//! outputs that are not an answer.

use super::parse_sqlfluff;
use crate::types::{Hit, ParseError};
use procio::Output;
use rules::RelPath;
use std::path::Path;

const FINDINGS: &[u8] = include_bytes!("fixtures/findings.json");
const CLEAN: &[u8] = include_bytes!("fixtures/clean.json");
const UNPARSABLE: &[u8] = include_bytes!("fixtures/unparsable.json");
const WARNINGS: &[u8] = include_bytes!("fixtures/warnings.json");
/// A templating violation in the report's shape, written by hand: TMP is read as PRS is.
const TEMPLATED: &[u8] = br#"[{"filepath": "t.sql", "violations": [{"start_line_no": 3, "start_line_pos": 1, "code": "TMP", "description": "Undefined jinja template variable: 'x'", "name": "", "warning": false}]}]"#;
const FROM_WHAT: &str = "LT01: Expected only single space before 'FROM' keyword. Found '  '.";

fn hit(path: &str, line: u32, col: u32, what: &str) -> Hit {
    Hit { path: RelPath::new(path), line: Some(line), col: Some(col), what: what.to_string() }
}

fn err(why: &str) -> Result<Vec<Hit>, ParseError> {
    Err(ParseError { why: why.to_string() })
}

#[test]
fn parse_sqlfluff_cases() {
    let plus = "LT01: Expected only single space before binary operator '+'. Found '  '.";
    let naked = "LT01: Expected only single space before naked identifier. Found '  '.";
    let prefix = "é".repeat(100);
    let long_error = format!("{prefix}tail");
    let rows: Vec<(&str, Option<i32>, &[u8], &[u8], &str, Result<Vec<Hit>, ParseError>)> = vec![
        ("findings in two files", Some(1), FINDINGS, b"", "/w", Ok(vec![
            hit("a.sql", 1, 9, FROM_WHAT),
            hit("sub/b.sql", 2, 6, plus),
            hit("sub/b.sql", 2, 9, naked),
        ])),
        ("a folder below the cwd", Some(1), FINDINGS, b"", "/w/sub", Ok(vec![hit("b.sql", 2, 6, plus), hit("b.sql", 2, 9, naked)])),
        ("clean", Some(0), CLEAN, b"", "/w", Ok(vec![])),
        ("a config warning is a finding", Some(0), WARNINGS, b"", "/w", Ok(vec![hit("a.sql", 1, 9, FROM_WHAT)])),
        ("a parse error", Some(1), UNPARSABLE, b"", "/w", err("sqlfluff could not read a.sql, so it did not check it: line 1: PRS: Couldn't find closing bracket for opening bracket.")),
        ("a templating error", Some(1), TEMPLATED, b"", "/w", err("sqlfluff could not read t.sql, so it did not check it: line 3: TMP: Undefined jinja template variable: 'x'")),
        ("exit 2", Some(2), b"", b"User Error: No dialect was specified.", "/w", err("sqlfluff stopped without a report: User Error: No dialect was specified.")),
        ("exit 2 first 200 bytes", Some(2), b"[]", long_error.as_bytes(), "/w", err(&format!("sqlfluff stopped without a report: {prefix}"))),
        ("invalid stdout on exit 1", Some(1), b"not json", b"", "/w", err("sqlfluff printed no JSON report: not json")),
        ("signal with valid JSON", None, b"[]", b"", "/w", err("sqlfluff stopped without a report: []")),
        ("lexing error outside folder", Some(1), br#"[{"filepath":"other.sql","violations":[
            {"start_line_no":4,"start_line_pos":2,"code":"LXR","description":"Unexpected token"}
        ]}]"#, b"", "/w/sub", err("sqlfluff could not read other.sql, so it did not check it: line 4: LXR: Unexpected token")),
        ("no JSON on exit 1", Some(1), b"", b"KeyError: 'Unknown dialect'\n", "/w", err("sqlfluff printed no JSON report: KeyError: 'Unknown dialect'\n")),
    ];
    for (label, code, stdout, stderr, folder, expected) in rows {
        let out = Output { code, stdout: stdout.to_vec(), stderr: stderr.to_vec() };
        assert_eq!(parse_sqlfluff(&out, "LT01", Path::new("/w"), Path::new(folder)), expected, "{label}");
    }
}
