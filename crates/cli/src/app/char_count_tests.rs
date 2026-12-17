// codechi:test zut
use super::char_count::char_count;

#[test]
fn char_count_counts_scalar_values() {
    for (text, expected) in [("", 0), ("abc", 3), ("é", 1), ("café", 4), ("🦘", 1), ("a🦘b", 3)] {
        assert_eq!(char_count(text), expected, "text {text:?}");
    }
}
