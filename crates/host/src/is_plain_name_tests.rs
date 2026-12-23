// codechi:test zut
use crate::is_plain_name::is_plain_name;

#[test]
fn one_complete_name() {
    for (name, expected) in [
        ("probe.txt", true), (".hidden", true), ("", false), (".", false), ("..", false),
        ("../x", false), ("a/b", false), ("a/", false), ("/x", false), ("./x", false),
    ] {
        assert_eq!(is_plain_name(name), expected, "{name:?}");
    }
}
