// codechi:test rit
//! Unit tests for gitleaks_sources.rs: paths written by hand; nothing is read from disk.

use super::gitleaks_sources;
use rules::RelPath;

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn gitleaks_sources_cases() {
    let rows: [(&str, &[&str], &[&str]); 5] = [
        ("one file", &["inside.txt"], &["inside.txt"]),
        ("files and folders, in order", &["sub", "inside.txt"], &["sub", "inside.txt"]),
        ("a path under another given path, either order", &["sub/deep.txt", "sub"], &["sub"]),
        ("the same path twice: once", &["inside.txt", "inside.txt"], &["inside.txt"]),
        ("a look-alike is not under", &["sub", "subx/a.txt"], &["sub", "subx/a.txt"]),
    ];
    for (case, only, want) in rows {
        assert_eq!(gitleaks_sources(&paths(only)), paths(want), "{case}");
    }
}
