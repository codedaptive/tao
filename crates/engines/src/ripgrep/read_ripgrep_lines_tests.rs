// codechi:test zut
use super::{read_ripgrep_lines, RipgrepLines};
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
                matched: vec![(RelPath::new("long"), 1, concat!(
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789",
                    "01234567890123456789012345678901234567890123456789\n",
                ).into())],
                binary: vec![],
            }),
        ),
        (
            "two submatches on one line",
            0,
            r#"{"type":"match","data":{"path":{"text":"./a.md"},"lines":{"text":"x x\r\n"},"line_number":4,"absolute_offset":15,"submatches":[{"match":{"text":"x"},"start":0,"end":1},{"match":{"text":"x"},"start":2,"end":3}]}}"#,
            Ok(RipgrepLines { matched: vec![(RelPath::new("a.md"), 4, "x x\r\n".into())], binary: vec![] }),
        ),
        ("no match", 1, r#"{"type":"summary","data":{"stats":{}}}"#, Ok(RipgrepLines { matched: vec![], binary: vec![] })),
        ("failed search", 2, "", Err(ParseError { why: "ripgrep did not exit 0 or 1".into() })),
    ] {
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: vec![] };
        assert_eq!(read_ripgrep_lines(&out), expected, "{name}");
    }
}
