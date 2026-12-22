// codechi:test rit
//! Unit tests for under_only.rs: file lists and `only` paths written by hand.

use crate::types::Stop;
use crate::under_only::under_only;
use rules::RelPath;
use std::path::PathBuf;

fn files(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

#[test]
fn under_only_cases() {
    let none = || Err(Stop::NoFiles { why: "no file of the rule under the paths given".to_string() });
    let listed = ["a.yml", "ci/b.yml", "ci/sub/c.yml", "cix/d.yml"];
    let cases: [(&str, &[&str], &[&str], Result<Vec<PathBuf>, Stop>); 6] = [
        ("no only: unchanged", &listed, &[], Ok(files(&listed))),
        ("a folder entry keeps what lies under it", &listed, &["ci"], Ok(files(&["ci/b.yml", "ci/sub/c.yml"]))),
        ("file entries, list order kept", &listed, &["cix/d.yml", "a.yml"], Ok(files(&["a.yml", "cix/d.yml"]))),
        ("cut to nothing", &listed, &["docs"], none()),
        ("an empty list stays empty", &[], &["ci"], Ok(vec![])),
        ("a backslash path read with '/'", &["ci\\b.yml"], &["ci"], Ok(files(&["ci\\b.yml"]))),
    ];
    for (label, list, only, expected) in cases {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        assert_eq!(under_only(files(list), &only), expected, "{label}");
    }
}
