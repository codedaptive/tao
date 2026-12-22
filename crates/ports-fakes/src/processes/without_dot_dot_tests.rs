// codechi:test zut
use super::without_dot_dot::without_dot_dot;
use std::path::Path;

#[test]
fn resolves_dot_components_by_text() {
    let rows = [
        ("./a/./b", "a/b"),
        ("a/b/../c", "a/c"),
        ("../../a", "../../a"),
        ("a/../../b", "../b"),
        #[cfg(unix)]
        ("/a/../../b", "/b"),
        #[cfg(windows)]
        (r"C:\a\..\..\b", r"C:\b"),
        #[cfg(windows)]
        (r"C:..\b", r"C:b"),
    ];
    for (input, expected) in rows {
        assert_eq!(without_dot_dot(Path::new(input)), Path::new(expected), "{input:?}");
    }
}
