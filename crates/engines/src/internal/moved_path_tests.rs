// codechi:test zut
//! ZUT for moved_path.rs: a path under a head form, taken lexically from its folder, named under the copy's top.

use crate::moved_path::moved_path;
use std::path::{Path, PathBuf};

pub(super) fn copy(rest: &str) -> String {
    let mut path = PathBuf::from("/c/copy");
    path.extend(rest.split_terminator('/'));
    path.to_string_lossy().into_owned()
}

#[test]
fn a_path_under_a_head_is_named_under_the_copy() {
    let heads = [PathBuf::from("/h/top"), PathBuf::from("/h/alt")];
    let cases = [
        ("/h/top/src/a.c", "/x", Some(copy("src/a.c"))),
        ("/h/top", "/x", Some("/c/copy".to_string())),
        ("../inc", "/h/top/build", Some(copy("inc"))),
        ("./a/../b.c", "/h/top", Some(copy("b.c"))),
        ("/h/top/../top/a.c", "/x", Some(copy("a.c"))),
        ("/h/topx/a", "/x", None),
        ("/elsewhere/a", "/h/top", None),
        ("a.c", "/elsewhere", None),
        ("../../../../h/top/a.c", "/x", Some(copy("a.c"))),
        ("/h/alt/a.c", "/x", Some(copy("a.c"))),
        ("", "/h/top", None),
    ];
    for (path, folder, want) in cases {
        let got = moved_path(path, Path::new(folder), &heads, Path::new("/c/copy"));
        assert_eq!(got.map(|moved| moved.to_string_lossy().into_owned()), want, "{path} from {folder}");
    }
}
