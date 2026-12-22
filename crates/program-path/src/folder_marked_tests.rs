// codechi:test zut
use crate::folder_marked::folder_marked;
use std::path::Path;

#[test]
fn only_a_trailing_separator_or_dot_component_marks_a_folder() {
    for (name, expected) in [
        ("a/", true),
        ("a/.", true),
        ("a/./", true),
        ("notes.txt.", false),
        ("a/..", false),
        ("a/./b", false),
        #[cfg(windows)]
        (r"a\.", true),
        #[cfg(unix)]
        (r"a\.", false),
    ] {
        assert_eq!(folder_marked(Path::new(name)), expected, "folder_marked {name}");
    }
}
