// codechi:test zut
use crate::dot_marked;
use std::path::Path;

#[test]
fn only_a_final_dot_component_after_a_separator_marks_a_path() {
    for (name, expected) in [
        ("a/.", true),
        ("a/./", true),
        ("a//.", true),
        ("a/.//", true),
        ("a/", false),
        ("a", false),
        ("notes.txt.", false),
        ("a/..", false),
        (".", false),
        ("a/./b", false),
        ("a/.b", false),
        #[cfg(windows)]
        (r"a\.", true),
        #[cfg(unix)]
        (r"a\.", false),
    ] {
        assert_eq!(dot_marked(Path::new(name)), expected, "dot_marked {name}");
    }
}
