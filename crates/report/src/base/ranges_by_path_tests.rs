// codechi:test zut

use super::ranges_by_path;
use ccvcslib::{AddedLines, LineRange};
use std::collections::BTreeMap;

#[test]
fn ranges_by_path_preserves_files_and_runs() {
    for (case, added, expected) in [
        (
            "runs as given",
            vec![AddedLines {
                path: "a.rs".into(),
                lines: vec![LineRange { start: 1, end: 3 }, LineRange { start: 6, end: 7 }],
            }],
            BTreeMap::from([("a.rs".into(), vec![1..3, 6..7])]),
        ),
        (
            "only lost lines",
            vec![AddedLines { path: "b.rs".into(), lines: vec![] }],
            BTreeMap::from([("b.rs".into(), vec![])]),
        ),
        (
            "several paths",
            vec![
                AddedLines { path: "src/a.rs".into(), lines: vec![LineRange { start: 4, end: 8 }] },
                AddedLines { path: "a.rs".into(), lines: vec![LineRange { start: 2, end: 3 }] },
            ],
            BTreeMap::from([("a.rs".into(), vec![2..3]), ("src/a.rs".into(), vec![4..8])]),
        ),
        ("no files", vec![], BTreeMap::new()),
    ] {
        assert_eq!(ranges_by_path(added), expected, "{case}");
    }
}
