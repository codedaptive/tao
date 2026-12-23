// codechi:test zut
use std::ffi::{OsStr, OsString};

use crate::beside_top::beside_top;

#[test]
fn names_beside_top_exclude_top_and_base_and_are_sorted() {
    let cases: [(&str, &[&str], &str, &[&str]); 6] = [
        ("top dropped", &["repo", "dep"], "repo", &["dep"]),
        ("base dropped", &["base", "dep"], "repo", &["dep"]),
        ("similar names kept", &["based", "base.txt"], "repo", &["base.txt", "based"]),
        ("sorted", &["z", "a", "m"], "repo", &["a", "m", "z"]),
        ("empty", &[], "repo", &[]),
        ("only excluded names", &["repo", "base"], "repo", &[]),
    ];
    for (name, input, top, expected) in cases {
        let input = input.iter().map(OsString::from).collect();
        let expected: Vec<OsString> = expected.iter().map(OsString::from).collect();
        assert_eq!(beside_top(input, OsStr::new(top)), expected, "{name}");
    }
}
