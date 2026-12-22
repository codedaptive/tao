// codechi:test zut
use super::{read_ripgrep_lines, RipgrepLines, RipgrepMatch};
use crate::types::ParseError;
use procio::Output;
use rules::RelPath;

#[test]
fn reads_full_matching_lines() {
    for (name, code, stdout, expected) in [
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
            ),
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
            r#"{"type":"match","data":{"path":{"text":"./a.md"},"lines":{"text":"x x\r\n"},"line_number":4,"absolute_offset":15,"submatches":[{"match":{"text":"x"},"start":0,"end":1},{"match":{"text":"x"},"start":2,"end":3}]}}"#,
            Ok(RipgrepLines { matched: vec![RipgrepMatch { path: RelPath::new("a.md"), line: 4, text: "x x\r\n".into(), submatches: vec!["x".into(), "x".into()] }], binary: vec![] }),
        ),
        (
            "bytes submatch", 0,
            r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"xy"},"line_number":2,"submatches":[{"match":{"bytes":"eQ=="}}]}}"#,
            Ok(RipgrepLines { matched: vec![RipgrepMatch {
                path: RelPath::new("b"), line: 2, text: "xy".into(), submatches: vec!["y".into()],
            }], binary: vec![] }),
        ),
        (
            "unreadable submatch", 0,
            r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":2,"submatches":[{}]}}"#,
            Err(ParseError { why: r#"invalid ripgrep record: {"type":"match","data":{"path":{"text":"b"},"lines":{"text":"x"},"line_number":2,"submatches":[{}]}}"#.into() }),
        ),
        ("no match", 1, r#"{"type":"summary","data":{"stats":{}}}"#, Ok(RipgrepLines { matched: vec![], binary: vec![] })),
        ("failed search", 2, "", Err(ParseError { why: "ripgrep did not exit 0 or 1".into() })),
    ] {
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: vec![] };
        assert_eq!(read_ripgrep_lines(&out), expected, "{name}");
    }
}
