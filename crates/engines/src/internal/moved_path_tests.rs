// codechi:test zut

use crate::moved_path::moved_path;
use program_path::joined_parts;
use std::path::{Path, PathBuf};

pub(super) fn copy(rest: &str) -> String {
    joined_parts(Path::new("/c/copy"), rest).to_string_lossy().into_owned()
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
        ("../../x", "rel", None),
        #[cfg(windows)]
        (r"C:..\b", "C:", None),
    ];
    for (path, folder, want) in cases {
        let got = moved_path(path, Path::new(folder), &heads, Path::new("/c/copy"));
        assert_eq!(got.map(|moved| moved.to_string_lossy().into_owned()), want, "{path} from {folder}");
    }
}

#[test]
fn a_relative_head_with_a_leading_parent_matches_only_the_kept_parent() {
    let heads = [PathBuf::from("../x")];
    let got = moved_path("../x", Path::new("."), &heads, Path::new("/c/copy"));
    assert_eq!(got.map(|moved| moved.to_string_lossy().into_owned()), Some("/c/copy".to_string()));
}
