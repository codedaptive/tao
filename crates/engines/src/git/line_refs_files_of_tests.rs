// codechi:test zut
use super::{line_refs_files_of, LineRefsFiles};
use crate::ripgrep::read_ripgrep_lines;
use procio::Output;
use rules::RelPath;

#[test]
fn line_refs_files_of_orders_citations_by_path_then_line() {
    let unordered = r#"{"type":"match","data":{"path":{"text":"z.md"},"lines":{"text":"x.rs:1\n"},"line_number":1,"absolute_offset":0,"submatches":[{"match":{"text":"x.rs:1"},"start":0,"end":6}]}}
{"type":"match","data":{"path":{"text":"a.md"},"lines":{"text":"x.rs:3\n"},"line_number":3,"absolute_offset":8,"submatches":[{"match":{"text":"x.rs:3"},"start":0,"end":6}]}}
{"type":"match","data":{"path":{"text":"a.md"},"lines":{"text":"x.rs:2\n"},"line_number":2,"absolute_offset":1,"submatches":[{"match":{"text":"x.rs:2"},"start":0,"end":6}]}}"#;
    let found = read_ripgrep_lines(&Output { code: Some(0), stdout: unordered.into(), stderr: vec![] }).unwrap();
    assert_eq!(line_refs_files_of(found, Default::default(), vec![]), LineRefsFiles {
        cited: vec![
            (RelPath::new("a.md"), 2, "x.rs:2\n".into()),
            (RelPath::new("a.md"), 3, "x.rs:3\n".into()),
            (RelPath::new("z.md"), 1, "x.rs:1\n".into()),
        ],
        counts: vec![],
    });
}
