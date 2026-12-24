// codechi:test zut
use super::{line_refs_files_of, LineRefsFiles};
use crate::ripgrep::{read_ripgrep_lines, RipgrepLines, RipgrepMatch};
use procio::Output;
use rules::RelPath;

#[test]
fn line_refs_files_of_keeps_binary_across_batches() {
    let counted = vec![
        RipgrepLines { binary: vec![RelPath::new("a.rs")], matched: vec![] },
        RipgrepLines {
            binary: vec![],
            matched: vec![RipgrepMatch { path: RelPath::new("a.rs"), line: 5, text: String::new(), submatches: vec![] }],
        },
    ];
    assert_eq!(line_refs_files_of(vec![], counted, vec![RelPath::new("a.rs")]).counts, vec![(RelPath::new("a.rs"), None)]);
}

#[test]
fn line_refs_files_of_orders_citations_by_path_then_line() {
    let unordered = r#"{"type":"match","data":{"path":{"text":"z.md"},"lines":{"text":"x.rs:1\n"},"line_number":1,"absolute_offset":0,"submatches":[{"match":{"text":"x.rs:1"},"start":0,"end":6}]}}
{"type":"match","data":{"path":{"text":"a.md"},"lines":{"text":"x.rs:3\n"},"line_number":3,"absolute_offset":8,"submatches":[{"match":{"text":"x.rs:3"},"start":0,"end":6}]}}
{"type":"match","data":{"path":{"text":"a.md"},"lines":{"text":"x.rs:2\n"},"line_number":2,"absolute_offset":1,"submatches":[{"match":{"text":"x.rs:2"},"start":0,"end":6}]}}"#;
    let found = read_ripgrep_lines(&Output { code: Some(0), stdout: unordered.into(), stderr: vec![] }).unwrap();
    assert_eq!(line_refs_files_of(vec![found], Default::default(), vec![]), LineRefsFiles {
        cited: vec![
            RipgrepMatch { path: RelPath::new("a.md"), line: 2, text: "x.rs:2\n".into(), submatches: vec!["x.rs:2".into()] },
            RipgrepMatch { path: RelPath::new("a.md"), line: 3, text: "x.rs:3\n".into(), submatches: vec!["x.rs:3".into()] },
            RipgrepMatch { path: RelPath::new("z.md"), line: 1, text: "x.rs:1\n".into(), submatches: vec!["x.rs:1".into()] },
        ],
        counts: vec![],
    });
}
