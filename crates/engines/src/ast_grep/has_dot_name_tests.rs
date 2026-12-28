// codechi:test zut
use super::has_dot_name;
use std::path::Path;

#[test]
fn has_dot_name_cases() {
    for (path, expected) in [
        ("src/a.rs", false), ("src.x/a.rs", false), (".hidden/a.rs", true),
        ("src/.cache/a.rs", true), ("src/.a.rs", true),
    ] {
        assert_eq!(has_dot_name(Path::new(path)), expected, "{path}");
    }
}
