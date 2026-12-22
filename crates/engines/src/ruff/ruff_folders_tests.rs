// codechi:test rit
//! Unit tests for ruff_folders.rs: paths written by hand, with the folders among them named by a predicate given by hand.

use super::ruff_folders;
use rules::RelPath;

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn ruff_folders_cases() {
    // (case, paths given, the entries that are folders, expected)
    let cases: [(&str, &[&str], &[&str], &[&str]); 10] = [
        ("a nested file gives its folder", &["a/b/c.py"], &[], &["a/b"]),
        ("two files of one folder give it once", &["src/a.py", "src/b.pyi"], &[], &["src"]),
        ("a top-level file gives `.`", &["c.py"], &[], &["."]),
        ("`.` swallows the folders given with it", &["src/a.py", "b.pyi", "lib/c.py"], &[], &["."]),
        ("a folder under another is dropped", &["a/b/c.py", "a/d.py"], &[], &["a"]),
        ("a folder whose name only starts like another stays", &["ab/c.py", "a/d.py"], &[], &["ab", "a"]),
        ("order of first appearance", &["z/a.py", "m/b.py", "z/c.py"], &[], &["z", "m"]),
        ("a folder stays itself", &["a/b"], &["a/b"], &["a/b"]),
        ("a top-level folder stays itself", &["lib"], &["lib"], &["lib"]),
        ("a file in a folder given is held by it", &["a", "a/b/c.py"], &["a"], &["a"]),
    ];
    for (label, given, folders, expected) in cases {
        let is_folder = |entry: &RelPath| folders.contains(&entry.as_str());
        assert_eq!(ruff_folders(paths(given), is_folder), paths(expected), "{label}");
    }
}
