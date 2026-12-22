// codechi:test zut
use super::number;

#[test]
fn number_cases() {
    for (input, expected) in [
        ("42:tail", Some((42, "tail"))),
        ("3x:", None),
        ("4294967296:", None),
    ] {
        assert_eq!(number(input), expected, "{input}");
    }
}
