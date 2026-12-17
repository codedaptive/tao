// codechi:test zut
use super::toml_quoted;

#[test]
fn quoted_basic_string() {
    for (name, input, expected) in [
        ("selector", "E711", r#""E711""#),
        ("quote", "a\"b", r#""a\"b""#),
        ("backslash", "a\\b", r#""a\\b""#),
        ("newline", "a\nb", r#""a\nb""#),
        ("carriage return", "a\rb", r#""a\rb""#),
        ("tab", "a\tb", r#""a\tb""#),
        ("control", "\u{1}", r#""\u0001""#),
        ("delete", "\u{7f}", r#""\u007F""#),
        ("unicode", "é", "\"é\""),
        ("empty", "", "\"\""),
    ] {
        assert_eq!(toml_quoted(input), expected, "{name}");
    }
}
