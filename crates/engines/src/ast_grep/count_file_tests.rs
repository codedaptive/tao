// codechi:test zut

use procio::Output;

use super::{count_file, parse_count_matches, CountMatch, FileCount};

const COUNT_RUST: &[u8] = include_bytes!("fixtures/count_rust.jsonl");

fn hand(text: &str, start_byte: usize, end_byte: usize, start_line: u32, end_line: u32, end_column: u32) -> CountMatch {
    CountMatch { file: "x.rs".into(), text: text.into(), start_byte, end_byte, start_line, end_line, end_column }
}

#[test]
fn a_files_lines_are_setup_or_tests() {
    let out = Output { code: Some(0), stdout: COUNT_RUST.to_vec(), stderr: Vec::new() };
    let all = parse_count_matches(&out).unwrap();
    let of = |file: &str| -> Vec<CountMatch> { all.iter().filter(|found| found.file == file).cloned().collect() };
    let column_zero = vec![hand("a\nfn t() {\nx\n}\nb\n", 0, 18, 0, 5, 0), hand("fn t() {\nx\n}\n", 2, 16, 1, 4, 0)];
    let rows: [(&str, Vec<CountMatch>, Option<FileCount>); 6] = [
        ("a.rs, nested, root last", of("src/a.rs"), Some(FileCount { setup: 10, tests: 7 })),
        ("b.rs, no test", of("src/b.rs"), None),
        ("c.rs, equal", of("src/c.rs"), Some(FileCount { setup: 1, tests: 1 })),
        ("d.rs, no trailing newline", of("src/d.rs"), Some(FileCount { setup: 1, tests: 3 })),
        ("test ending at column 0", column_zero, Some(FileCount { setup: 2, tests: 3 })),
        ("no matches", Vec::new(), None),
    ];
    for (row, matches, expected) in rows {
        let refs: Vec<&CountMatch> = matches.iter().collect();
        assert_eq!(count_file(&refs), expected, "{row}");
    }
}

#[test]
fn count_edges_per_file() {
    let stdout = include_bytes!("fixtures/count_edges_rust.jsonl").to_vec();
    let out = Output { code: Some(0), stdout, stderr: Vec::new() };
    let all = parse_count_matches(&out).unwrap();
    let of = |file: &str| -> Vec<CountMatch> { all.iter().filter(|found| found.file == file).cloned().collect() };
    let last = of("last.rs");
    let root = last.iter().find(|found| found.start_byte == 0).unwrap();
    assert_eq!((root.end_line, root.end_column), (7, 0));
    assert!(root.text.ends_with('\n'));
    let only = of("only.rs");
    assert_eq!((only[0].start_line, only[1].start_line), (1, 0));
    let whitespace = of("whitespace.rs");
    assert_eq!(whitespace.len(), 1);
    assert_eq!(whitespace[0].text, "");
    let python = "def test_x():\n    assert True";
    let identical = vec![hand(python, 0, 29, 0, 1, 15), hand(python, 0, 29, 0, 1, 15)];
    let rows = [
        ("newline ending", last, Some(FileCount { setup: 3, tests: 3 })),
        ("empty", of("empty.rs"), None),
        ("whitespace", whitespace, None),
        ("test before root", only, Some(FileCount { setup: 1, tests: 3 })),
        ("identical ranges", identical, Some(FileCount { setup: 0, tests: 2 })),
        ("widest at same start, overlapping tests", vec![
            hand("a", 0, 1, 0, 0, 1), hand("a\nb\nc", 0, 5, 0, 2, 1), hand("a\nb", 0, 3, 0, 1, 1),
        ], Some(FileCount { setup: 1, tests: 2 })),
        ("same line ends at zero", vec![hand("a", 0, 1, 0, 0, 1), hand("", 0, 0, 0, 0, 0)],
            Some(FileCount { setup: 0, tests: 1 })),
    ];
    let mut failed = Vec::new();
    for (row, matches, expected) in rows {
        let refs: Vec<&CountMatch> = matches.iter().collect();
        if std::panic::catch_unwind(|| assert_eq!(count_file(&refs), expected, "{row}")).is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
