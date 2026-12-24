// codechi:test zut
use crate::test_json::to_json;

#[test]
fn a_string_escapes_quote_backslash_and_control_characters() {
    let cases = [
        ("a\"b", r#""a\"b""#),
        ("a\\b", r#""a\\b""#),
        ("a\nb", r#""a\nb""#),
        ("a\rb", r#""a\rb""#),
        ("a\tb", r#""a\tb""#),
        ("a\u{1}b", r#""a\u0001b""#),
        ("a\u{1f}b", r#""a\u001fb""#),
        ("a b", r#""a b""#),
    ];
    for (input, expected) in cases {
        assert_eq!(to_json(&input), expected, "input: {input:?}");
    }
}
