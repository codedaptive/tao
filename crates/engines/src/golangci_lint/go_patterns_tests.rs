//! Unit tests for go_patterns.rs: paths written by hand, folders and Go-holding patterns told by fixed lists; nothing is read
//! from disk.

use super::go_patterns;
use rules::RelPath;
use std::ffi::OsString;

#[test]
fn go_patterns_cases() {
    let folders = ["one", "one/deep", "docs"];
    // The patterns that match a Go file: `docs` holds none.
    let with_go = [".", "./one", "./one/...", "./one/deep", "./one/deep/...", "./two"];
    let rows: [(&str, &[&str], &[&str]); 8] = [
        ("no paths", &[], &[]),
        ("a file: the package of its folder", &["one/main.go"], &["./one"]),
        ("a file at the top: the top package", &["top.go"], &["."]),
        ("a file in a folder below: that folder only", &["one/deep/deep.go"], &["./one/deep"]),
        ("a folder: everything under it", &["one"], &["./one/..."]),
        ("files of one package: it once, in order", &["two/main.go", "one/main.go", "two/other.go"], &["./two", "./one"]),
        ("a folder with no Go file is left out", &["docs", "one/main.go"], &["./one"]),
        ("a file whose folder holds no Go file", &["docs/README.md"], &[]),
    ];
    for (case, only, want) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let got = go_patterns(&only, |path| folders.contains(&path.as_str()), |pattern| with_go.contains(&pattern));
        let want: Vec<OsString> = want.iter().map(OsString::from).collect();
        assert_eq!(got, want, "{case}");
    }
}
