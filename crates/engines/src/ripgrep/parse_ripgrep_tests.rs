// codechi:test zut
use super::parse_ripgrep;
use crate::Hit;
use procio::Output;
use rules::RelPath;
use std::path::Path;

#[test]
fn drops_matches_for_a_file_marked_binary_at_offset_zero() {
    let stdout = r#"{"type":"begin","data":{"path":{"text":"data/note.md"}}}
{"type":"match","data":{"path":{"text":"data/note.md"},"lines":{"text":"needle in Markdown\n"},"line_number":2,"absolute_offset":8,"submatches":[{"match":{"text":"needle"},"start":0,"end":6}]}}
{"type":"end","data":{"path":{"text":"data/note.md"},"binary_offset":null,"stats":{"elapsed":{"secs":0,"nanos":652416,"human":"0.000652s"},"searches":1,"searches_with_match":1,"bytes_searched":27,"bytes_printed":251,"matched_lines":1,"matches":1}}}
{"type":"begin","data":{"path":{"text":"data/binary.bin"}}}
{"type":"match","data":{"path":{"text":"data/binary.bin"},"lines":{"text":"needle in binary\n"},"line_number":2,"absolute_offset":1,"submatches":[{"match":{"text":"needle"},"start":0,"end":6}]}}
{"type":"end","data":{"path":{"text":"data/binary.bin"},"binary_offset":0,"stats":{"elapsed":{"secs":0,"nanos":9292,"human":"0.000009s"},"searches":1,"searches_with_match":1,"bytes_searched":18,"bytes_printed":255,"matched_lines":1,"matches":1}}}
{"type":"begin","data":{"path":{"text":"data/code.rs"}}}
{"type":"match","data":{"path":{"text":"data/code.rs"},"lines":{"text":"let needle = 1;\n"},"line_number":3,"absolute_offset":14,"submatches":[{"match":{"text":"needle"},"start":4,"end":10}]}}
{"type":"end","data":{"path":{"text":"data/code.rs"},"binary_offset":null,"stats":{"elapsed":{"secs":0,"nanos":186875,"human":"0.000187s"},"searches":1,"searches_with_match":1,"bytes_searched":30,"bytes_printed":250,"matched_lines":1,"matches":1}}}
{"data":{"elapsed_total":{"human":"0.016562s","nanos":16562333,"secs":0},"stats":{"bytes_printed":756,"bytes_searched":75,"elapsed":{"human":"0.000849s","nanos":848583,"secs":0},"matched_lines":3,"matches":3,"searches":3,"searches_with_match":3}},"type":"summary"}"#;
    let out = Output { code: Some(0), stdout: stdout.into(), stderr: Vec::new() };
    let folder = Path::new("repo");
    assert_eq!(parse_ripgrep(&out, "needle", folder, folder).unwrap(), vec![
        Hit { path: RelPath::new("data/note.md"), line: Some(2), col: None, what: "matches needle: needle in Markdown".into() },
        Hit { path: RelPath::new("data/code.rs"), line: Some(3), col: None, what: "matches needle: let needle = 1;".into() },
    ]);
}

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
