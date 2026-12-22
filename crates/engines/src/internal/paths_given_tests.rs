// codechi:test rit
//! Unit tests for paths_given.rs: `only` entries against a listing written by hand.

use crate::paths_given::paths_given;
use rules::RelPath;

fn paths(list: &[&str]) -> Vec<RelPath> {
    list.iter().map(|path| RelPath::new(path)).collect()
}

#[test]
fn paths_given_cases() {
    let listed = paths(&["src/a.py", "src/sub/b.py", "lib/c.py"]);
    let cases: [(&str, &[&str], Option<&[RelPath]>, &[&str]); 6] = [
        ("a listed file and a folder holding one, in order", &["src/sub", "lib/c.py"], Some(&listed), &["src/sub", "lib/c.py"]),
        ("a deleted or ignored file is dropped", &["src/gone.py", "src/a.py"], Some(&listed), &["src/a.py"]),
        ("a look-alike folder holds nothing", &["sr"], Some(&listed), &[]),
        ("an empty listing keeps nothing", &["src"], Some(&[]), &[]),
        ("no listing: only as given", &["src/gone.py", "lib"], None, &["src/gone.py", "lib"]),
        ("an empty only stays empty", &[], Some(&listed), &[]),
    ];
    for (label, only, files, expected) in cases {
        assert_eq!(paths_given(&paths(only), files), paths(expected), "{label}");
    }
}
