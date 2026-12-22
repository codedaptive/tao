// codechi:test zut
use super::plain_session_name;

#[test]
fn plain_names() {
    for (name, expected) in [
        ("", false), ("a/b", false), ("a\\b", false), ("a:b", false),
        ("a\0b", false), ("..", false), ("a..b", false),
        ("test-session", true), ("a.b", true), ("s1", true),
    ] {
        assert_eq!(plain_session_name(name), expected, "{name:?}");
    }
}
