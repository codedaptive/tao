// codechi:test rit
//! Unit test for changed_files.rs.

use super::changed_files;
use ccvcslib::{ChangeKind, ChangedPath};
use rules::RelPath;
use std::path::{Path, PathBuf};

fn change(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.to_string(), kind }
}

fn renamed(from: &str, path: &str) -> ChangedPath {
    change(path, ChangeKind::Renamed { from: from.to_string() })
}

#[test]
fn lists_every_changed_file_under_the_folder() {
    // The folder is `sub`, a subfolder of the top; `gone` says yes only to the paths listed in each row.
    let cases: [(&str, Vec<ChangedPath>, &[&str], &[&str], &[&str]); 10] = [
        ("modified", vec![change("a.rs", ChangeKind::Changed)], &[], &[], &["a.rs"]),
        ("added, a copy among them", vec![change("copy.rs", ChangeKind::Added)], &[], &[], &["copy.rs"]),
        ("deleted", vec![change("old.rs", ChangeKind::Deleted)], &[], &["old.rs"], &["old.rs"]),
        ("type-changed", vec![change("link", ChangeKind::Changed)], &[], &[], &["link"]),
        ("a rename with nothing left behind", vec![renamed("x/old.rs", "y/new.rs")], &[], &["x/old.rs"], &[
            "x/old.rs", "y/new.rs",
        ]),
        ("a rename with a file at the old path", vec![renamed("old.rs", "new.rs")], &[], &[], &["new.rs"]),
        ("untracked inside the folder", vec![], &["sub/u.rs", "sub/d/v.rs"], &[], &["d/v.rs", "u.rs"]),
        ("untracked outside the folder", vec![], &["other/u.rs", "top.rs"], &[], &[]),
        (
            "a path listed twice",
            vec![change("a.rs", ChangeKind::Changed), renamed("a.rs", "b.rs")],
            &["sub/b.rs"],
            &["a.rs"],
            &["a.rs", "b.rs"],
        ),
        (
            "sorted",
            vec![change("z.rs", ChangeKind::Changed), change("B.rs", ChangeKind::Added)],
            &["sub/m/a.rs", "sub/a.rs"],
            &[],
            &["B.rs", "a.rs", "m/a.rs", "z.rs"],
        ),
    ];
    for (name, changes, untracked, gone, expected) in cases {
        let untracked: Vec<PathBuf> = untracked.iter().map(PathBuf::from).collect();
        let is_gone = |from: &str| gone.contains(&from);
        let files = changed_files(&changes, &untracked, Path::new("/repo"), Path::new("/repo/sub"), &is_gone);
        let expected: Vec<RelPath> = expected.iter().map(|path| RelPath::new(path)).collect();
        assert_eq!(files, expected, "{name}");
    }
}
