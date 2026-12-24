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
        ("dir/a:b.swift", "dir/a:b.swift"),
        ("dir/a:/c", "dir/a:/c"),
        #[cfg(windows)]
        (r"dir\a:b.swift", r"dir\a:b.swift"),
        #[cfg(windows)]
        (r"C:\dir\a:b.swift", r"C:\dir\a:b.swift"),
        #[cfg(windows)]
        (r"C:dir\a:b.swift", r"C:dir\a:b.swift"),
    ] {
        assert_eq!(folded(Path::new(input)), Path::new(expected), "{input:?}");
    }
}
