// codechi:test zut
use super::changed_files;
use ports::{ChangeKind, ChangedPath};
use rules::RelPath;
use std::path::{Path, PathBuf};

#[test]
fn lists_every_changed_file_under_the_folder() {
    let cases = [
        ("modified", vec![ChangedPath { path: "a.rs".into(), kind: ChangeKind::Changed }], vec![], vec![], vec![("a.rs", Some(ChangeKind::Changed))]),
        ("added", vec![ChangedPath { path: "a.rs".into(), kind: ChangeKind::Added }], vec![], vec![], vec![("a.rs", Some(ChangeKind::Added))]),
        ("deleted", vec![ChangedPath { path: "old.rs".into(), kind: ChangeKind::Deleted }], vec![], vec![], vec![("old.rs", Some(ChangeKind::Deleted))]),
        ("rename gone", vec![ChangedPath { path: "new.rs".into(), kind: ChangeKind::Renamed { from: "old.rs".into() } }], vec![], vec!["old.rs"], vec![("new.rs", Some(ChangeKind::Renamed { from: "old.rs".into() })), ("old.rs", None)]),
        ("rename retained", vec![ChangedPath { path: "new.rs".into(), kind: ChangeKind::Renamed { from: "old.rs".into() } }], vec![], vec![], vec![("new.rs", Some(ChangeKind::Renamed { from: "old.rs".into() }))]),
        ("sorted untracked", vec![ChangedPath { path: "z.rs".into(), kind: ChangeKind::Changed }], vec!["sub/m.rs", "sub/a.rs", "outside.rs"], vec![], vec![("a.rs", None), ("m.rs", None), ("z.rs", Some(ChangeKind::Changed))]),
        ("duplicate untracked", vec![], vec!["sub/a.rs", "sub/a.rs"], vec![], vec![("a.rs", None)]),
    ];
    for (name, changes, untracked, gone, expected) in cases {
        let paths: Vec<PathBuf> = untracked.iter().map(PathBuf::from).collect();
        let got = changed_files(&changes, &paths, Path::new("/repo"), Path::new("/repo/sub"), &|path| gone.contains(&path));
        let expected: Vec<_> = expected.into_iter().map(|(path, kind)| (RelPath::new(path), kind)).collect();
        assert_eq!(got, expected, "{name}");
    }
}
