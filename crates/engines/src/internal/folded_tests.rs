// codechi:test zut
use crate::folded::folded;
use std::path::{Path, PathBuf};

#[test]
fn folded_rows() {
    for (path, expected) in [
        ("./a/b", "a/b"),
        ("a/../b", "b"),
        ("/p/../../p/x", "/p/x"),
        ("../a", "../a"),
        ("/a/b/..", "/a"),
    ] {
        assert_eq!(folded(Path::new(path)), PathBuf::from(expected), "{path}");
    }
}
