// codechi:test zut
use super::{read_ripgrep_lines, RipgrepLines, RipgrepMatch};
use crate::types::ParseError;
use procio::Output;
use rules::RelPath;

#[test]
fn reads_full_matching_lines() {
    let invalid = |excerpt: &str| Err(ParseError { why: format!("invalid ripgrep record: {excerpt}") });
    let bad = |name, record: &'static str| (name, 0, record.as_bytes(), invalid(record));
    let boundary = |line| Ok(RipgrepLines {
        matched: vec![RipgrepMatch { path: RelPath::new("b"), line, text: "x".into(), submatches: vec![] }],
        binary: vec![],
    });
    let hundred = format!("{{\"note\":\"{}", "é".repeat(91));
    let long = format!("{hundred}tail\"}}");
    let rows: [(&str, i32, &[u8], Result<RipgrepLines, ParseError>); 21] = [
        ("exit before malformed record", 2, b"{}", Err(ParseError { why: "ripgrep did not exit 0 or 1".into() })),
        ("binary path from end", 0, br#"{"type":"end","data":{"path":{"text":"b"},"binary_offset":7}}"#,
            Ok(RipgrepLines { matched: vec![], binary: vec![RelPath::new("b")] })),
        ("non-UTF-8", 0, &[0xff][..], Err(ParseError { why: "ripgrep: invalid utf-8 sequence of 1 bytes from index 0".into() })),
        ("blank lines around line zero", 0,
            b"\n{\"type\":\"match\",\"data\":{\"path\":{\"text\":\"b\"},\"lines\":{\"text\":\"x\"},\"line_number\":0,\"submatches\":[]}}\n\n", boundary(0)),
        ("maximum line", 0,
            br#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":4294967295,"submatches":[]}}"#, boundary(4294967295)),
        bad("missing type", r#"{"data":{}}"#),
        bad("numeric type", r#"{"type":5}"#),
        ("line overflow", 0,
            br#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":4294967296,"submatches":[]}}"#,
            invalid(r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":4294967296,"submatche"#)),
        bad("negative line", r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":-1,"submatches":[]}}"#),
        bad("fractional line", r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":1.5,"submatches":[]}}"#),
        bad("missing line text", r#"{"type":"match","data":{"path":{"text":"b"},"line_number":1,"submatches":[]}}"#),
        bad("missing submatches", r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":1}}"#),
        bad("object submatches", r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":1,"submatches":{}}}"#),
        ("100 character excerpt", 0, long.as_bytes(), invalid(&hundred)),
        bad("end without path", r#"{"type":"end","data":{"binary_offset":null}}"#),
        (
            "300 characters and newline",
            0,
            concat!(
                r#"{"type":"match","data":{"path":{"text":"long"},"lines":{"text":""#,
                "01234567890123456789012345678901234567890123456789",
                "01234567890123456789012345678901234567890123456789",
                "01234567890123456789012345678901234567890123456789",
                "01234567890123456789012345678901234567890123456789",
                "01234567890123456789012345678901234567890123456789",
                "01234567890123456789012345678901234567890123456789",
                r#"\n"},"line_number":1,"absolute_offset":0,"submatches":[{"match":{"text":"012"},"start":0,"end":3}]}}"#,
            ).as_bytes(),
            Ok(RipgrepLines {
                matched: vec![RipgrepMatch { path: RelPath::new("long"), line: 1, text: concat!(
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789\n",
                ).into(), submatches: vec!["012".into()] }],
                binary: vec![],
            }),
        ),
        (
            "two submatches on one line",
            0,
            br#"{"type":"match","data":{"path":{"text":"./a.md"},"lines":{"text":"x x\r\n"},"line_number":4,"absolute_offset":15,"submatches":[{"match":{"text":"x"},"start":0,"end":1},{"match":{"text":"x"},"start":2,"end":3}]}}"#,
            Ok(RipgrepLines { matched: vec![RipgrepMatch { path: RelPath::new("a.md"), line: 4, text: "x x\r\n".into(), submatches: vec!["x".into(), "x".into()] }], binary: vec![] }),
        ),
        (
            "bytes submatch", 0,
            br#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"xy"},"line_number":2,"submatches":[{"match":{"bytes":"eQ=="}}]}}"#,
            Ok(RipgrepLines { matched: vec![RipgrepMatch {
                path: RelPath::new("b"), line: 2, text: "xy".into(), submatches: vec!["y".into()],
            }], binary: vec![] }),
        ),
        (
            "unreadable submatch", 0,
            br#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":2,"submatches":[{}]}}"#,
            Err(ParseError { why: r#"invalid ripgrep record: {"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":2,"submatches":[{}]}}"#.into() }),
        ),
        ("no match", 1, br#"{"type":"summary","data":{"stats":{}}}"#, Ok(RipgrepLines { matched: vec![], binary: vec![] })),
        ("failed search", 2, b"", Err(ParseError { why: "ripgrep did not exit 0 or 1".into() })),
    ];
    let mut failures = Vec::new();
    for (name, code, stdout, expected) in rows {
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: vec![] };
        let got = read_ripgrep_lines(&out);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, wanted {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
