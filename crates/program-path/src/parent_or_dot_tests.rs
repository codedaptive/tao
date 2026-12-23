// codechi:test zut
use crate::parent_or_dot;
use std::path::Path;

#[test]
fn the_parent_unless_it_is_missing_or_empty_else_dot() {
    for (name, expected) in [
        ("a/b", "a"),
        ("b", "."),
        ("", "."),
        ("/", "."),
        ("/a", "/"),
        ("a/b/", "a"),
        ("./a", "."),
        ("a/", "."),
        (".", "."),
        ("..", "."),
        ("//a", "/"),
        ("a//b", "a"),
        #[cfg(windows)]
        (r"C:\a", r"C:\"),
    ] {
        assert_eq!(parent_or_dot(Path::new(name)), Path::new(expected), "parent_or_dot {name}");
    }
}
