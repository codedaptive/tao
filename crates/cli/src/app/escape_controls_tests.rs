// codechi:test zut
use super::escape_controls::escape_controls;

#[test]
fn control_escape_rows() {
    for (name, input, expected) in [
        ("nul", "\0", "\\u{0}"),
        ("backspace", "\u{8}", "\\u{8}"),
        ("tab", "\t", "\t"),
        ("line feed", "\n", "\n"),
        ("vertical tab", "\u{b}", "\\u{b}"),
        ("unit separator", "\u{1f}", "\\u{1f}"),
        ("tilde", "~", "~"),
        ("del", "\u{7f}", "\\u{7f}"),
        ("c1 first", "\u{80}", "\\u{80}"),
        ("c1 last", "\u{9f}", "\\u{9f}"),
        ("nonbreaking space", "\u{a0}", "\u{a0}"),
        ("unicode text", "hello é 漢 😀", "hello é 漢 😀"),
        ("escape", "\u{1b}", "\\u{1b}"),
        ("carriage return", "\r", "\\u{d}"),
        ("bell", "\u{7}", "\\u{7}"),
        ("csi", "\u{9b}", "\\u{9b}"),
        ("mixed", "a\u{1b}b\rc\u{7}d\u{7f}e\u{9b}f\t\n", "a\\u{1b}b\\u{d}c\\u{7}d\\u{7f}e\\u{9b}f\t\n"),
    ] {
        assert_eq!(escape_controls(input), expected, "{name}");
    }
}
