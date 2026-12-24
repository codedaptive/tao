// codechi:test zut

use crate::base::fold_added_files;
use ports::{ChangeKind, ChangedPath};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

fn change(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.to_string(), kind }
}

fn map(entries: &[(&str, Vec<Range<u32>>)]) -> BTreeMap<PathBuf, Vec<Range<u32>>> {
    entries.iter().map(|(path, ranges)| (PathBuf::from(path), ranges.clone())).collect()
}

type Lines = BTreeMap<PathBuf, Vec<Range<u32>>>;

#[test]
fn added_files_are_folded_in_whole() {
    let rows: Vec<(&str, Lines, Vec<ChangedPath>, Lines)> = vec![
        (
            "an added path missing from the map is inserted whole",
            map(&[("a.rs", vec![2..3])]),
            vec![change("Cargo.toml", ChangeKind::Added)],
            map(&[("a.rs", vec![2..3]), ("Cargo.toml", vec![1..u32::MAX])]),
        ),
        (
            "an added path already a key is replaced whole",
            map(&[("a.rs", vec![2..3])]),
            vec![change("a.rs", ChangeKind::Added)],
            map(&[("a.rs", vec![1..u32::MAX])]),
        ),
        (
            "an added path keyed with no ranges is folded in whole",
            map(&[("a.rs", vec![])]),
            vec![change("a.rs", ChangeKind::Added)],
            map(&[("a.rs", vec![1..u32::MAX])]),
        ),
        (
            "changed, deleted and renamed paths insert nothing",
            map(&[("a.rs", vec![2..3])]),
            vec![
                change("b.rs", ChangeKind::Changed),
                change("c.rs", ChangeKind::Deleted),
                change("d.rs", ChangeKind::Renamed { from: "old.rs".to_string() }),
            ],
            map(&[("a.rs", vec![2..3])]),
        ),
        ("no changes change nothing", map(&[("a.rs", vec![2..3])]), Vec::new(), map(&[("a.rs", vec![2..3])])),
    ];
    for (name, mut lines, changes, expected) in rows {
        fold_added_files(&mut lines, changes);
        assert_eq!(lines, expected, "{name}");
    }
}
