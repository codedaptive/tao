// codechi:test zut
use super::is_python_identifier;

#[test]
fn python_identifier_cases() {
    for (word, valid) in [
        ("", false), ("_", true), ("_a2", true), ("α_3", true), ("1x", false), ("a.b", false), ("a-b", false),
    ] {
        assert_eq!(is_python_identifier(word), valid, "{word}");
    }
}
