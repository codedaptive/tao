// codechi:test zut
//! Unit tests for fold_added_files.rs.

use crate::fold_added_files;
use ccvcslib::{ChangeKind, ChangedPath};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

fn change(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.to_string(), kind }
}

fn map(entries: &[(&str, Vec<Range<u32>>)]) -> BTreeMap<PathBuf, Vec<Range<u32>>> {
    entries.iter().map(|(path, ranges)| (PathBuf::from(path), ranges.clone())).collect()
}

#[test]
fn added_files_are_folded_in_whole_unless_already_keyed() {
    let rows: Vec<(&str, Vec<ChangedPath>, BTreeMap<PathBuf, Vec<Range<u32>>>)> = vec![
        (
            "an added path missing from the map is inserted whole",
            vec![change("Cargo.toml", ChangeKind::Added)],
            map(&[("a.rs", vec![2..3]), ("Cargo.toml", vec![1..u32::MAX])]),
        ),
        (
            "an added path already a key keeps its ranges",
            vec![change("a.rs", ChangeKind::Added)],
            map(&[("a.rs", vec![2..3])]),
        ),
        (
            "changed, deleted and renamed paths insert nothing",
            vec![
                change("b.rs", ChangeKind::Changed),
                change("c.rs", ChangeKind::Deleted),
                change("d.rs", ChangeKind::Renamed { from: "old.rs".to_string() }),
            ],
            map(&[("a.rs", vec![2..3])]),
        ),
        ("no changes change nothing", Vec::new(), map(&[("a.rs", vec![2..3])])),
    ];
    for (name, changes, expected) in rows {
        let mut lines = map(&[("a.rs", vec![2..3])]);
        fold_added_files(&mut lines, changes);
        assert_eq!(lines, expected, "{name}");
    }
}
