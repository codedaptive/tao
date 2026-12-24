// codechi:test zut
use crate::folded;
use std::path::Path;

#[test]
fn folds_dot_components_by_text() {
    for (input, expected) in [
        ("./a/./b", "a/b"),
        ("a/b/../c", "a/c"),
        ("a/b/..", "a"),
        #[cfg(unix)]
        ("/a/b/..", "/a"),
        #[cfg(windows)]
        (r"C:\a\b\..", r"C:\a"),
        ("../../a", "../../a"),
        ("a/../../b", "../b"),
        #[cfg(unix)]
        ("/a/../../b", "/b"),
        #[cfg(windows)]
        (r"C:\a\..\..\b", r"C:\b"),
        #[cfg(windows)]
        (r"C:..\b", r"C:..\b"),
    ] {
        assert_eq!(folded(Path::new(input)), Path::new(expected), "{input:?}");
    }
}
