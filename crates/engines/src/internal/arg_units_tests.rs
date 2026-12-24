// codechi:test zut
use super::arg_units;
use std::ffi::OsStr;

#[test]
fn argument_units_follow_windows_quoting() {
    for (name, arg, expected) in [
        ("ordinary", "a", 1),
        ("empty", "", 2),
        ("space", "a b", 5),
        ("tab", "a\tb", 5),
        ("accent", "é", 1),
        ("surrogate pair", "😀", 2),
        ("quote", "a\"b", 4),
        ("backslash before quote", "a\\\"b", 6),
        ("unquoted trailing backslash", "a\\", 2),
        ("quoted trailing backslash", "a b\\", 7),
        ("backslashes without quotes", "\\\\", 2),
    ] {
        assert_eq!(arg_units(OsStr::new(arg)), expected, "{name}");
    }
}
