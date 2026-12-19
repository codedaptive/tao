// codechi:test zut
use super::parse_ripgrep;
use crate::Hit;
use procio::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn reads_matching_lines_or_rejects_the_answer() {
    let matched = r#"{"type":"begin","data":{"path":{"text":"./a.md"}}}
{"type":"match","data":{"path":{"text":"./a.md"},"lines":{"text":"x x \r\n"},"line_number":4,"absolute_offset":15,"submatches":[{"match":{"text":"x"},"start":0,"end":1},{"match":{"text":"x"},"start":2,"end":3}]}}
{"type":"end","data":{"path":{"text":"./a.md"},"binary_offset":null,"stats":{}}}
{"type":"summary","data":{"stats":{}}}"#;
    let long = concat!(
        r#"{"type":"match","data":{"path":{"text":"b"},"lines":{"text":""#,
        "xé234567890123456789012345678901234567890123456789",
        "01234567890123456789012345678901234567890123456789",
        "01234567890123456789012345678901234567890123456789",
        "01234567890123456789012345678901234567890123456789extra",
        r#"\n"},"line_number":1,"absolute_offset":0,"submatches":[{"match":{"text":"x"},"start":0,"end":1}]}}"#,
    );
    let bytes = r#"{"type":"match","data":{"path":{"bytes":"Yw=="},"lines":{"bytes":"eP8K"},"line_number":2,"absolute_offset":3,"submatches":[{"match":{"text":"x"},"start":0,"end":1}]}}"#;
    let no_match = r#"{"type":"begin","data":{"path":{"text":"d"}}}
{"type":"end","data":{"path":{"text":"d"},"binary_offset":null,"stats":{}}}
{"type":"summary","data":{"stats":{}}}"#;
    let truncated = concat!(
        "matches x: xé234567890123456789012345678901234567890123456789",
        "01234567890123456789012345678901234567890123456789",
        "01234567890123456789012345678901234567890123456789",
        "01234567890123456789012345678901234567890123456789",
    );
    let hit = |path, line, what: &str| Hit { path: RelPath::new(path), line: Some(line), col: None, what: what.into() };
    let folder = Path::new("repo");
    for (code, stdout, stderr, expected) in [
        (0, matched, "", Some(vec![hit("a.md", 4, "matches x: x x ")])),
        (0, long, "", Some(vec![hit("b", 1, truncated)])),
        (0, bytes, "", Some(vec![hit("c", 2, "matches x: x�")])),
        (1, no_match, "", Some(vec![])),
        (2, "", "rg: file cannot be read", None),
        (0, "not JSON", "", None),
        (0, r#"{"type":"match","data":{}}"#, "", None),
    ] {
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: stderr.into() };
        assert_eq!(parse_ripgrep(&out, "x", folder, folder).ok(), expected, "exit {code}: {stdout}");
    }
}
