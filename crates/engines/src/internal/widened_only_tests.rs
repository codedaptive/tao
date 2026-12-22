// codechi:test rit
//! Unit tests for widened_only.rs: `only` kept as given, with the old path of each rename into it added once.

use crate::widened_only::widened_only;
use ccvcslib::{ChangeKind, ChangedPath};
use rules::RelPath;

fn change(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.to_string(), kind }
}

fn renamed(from: &str, path: &str) -> ChangedPath {
    change(path, ChangeKind::Renamed { from: from.to_string() })
}

#[test]
fn only_gains_the_old_path_of_each_rename_into_it() {
    let cases: [(&str, &[&str], Vec<ChangedPath>, &[&str]); 6] = [
        ("an empty only stays empty", &[], vec![renamed("old/a.rs", "src/a.rs")], &[]),
        ("a rename under a folder entry", &["src"], vec![renamed("old/a.rs", "src/a.rs")], &["src", "old/a.rs"]),
        ("a rename onto a file entry", &["src/a.rs"], vec![renamed("lib/a.rs", "src/a.rs")], &["src/a.rs", "lib/a.rs"]),
        ("a rename no entry covers", &["src"], vec![renamed("old/a.rs", "srcx/a.rs")], &["src"]),
        (
            "no rename",
            &["src"],
            vec![
                change("src/a.rs", ChangeKind::Added),
                change("src/b.rs", ChangeKind::Changed),
                change("src/c.rs", ChangeKind::Deleted),
            ],
            &["src"],
        ),
        (
            "two renames from one path",
            &["src"],
            vec![renamed("old/a.rs", "src/a.rs"), renamed("old/a.rs", "src/b.rs")],
            &["src", "old/a.rs"],
        ),
    ];
    for (name, only, changes, want) in cases {
        let only: Vec<RelPath> = only.iter().map(|entry| RelPath::new(entry)).collect();
        let want: Vec<RelPath> = want.iter().map(|entry| RelPath::new(entry)).collect();
        assert_eq!(widened_only(&only, &changes), want, "{name}");
    }
}
