// codechi:test zut
use super::number;

#[test]
fn number_cases() {
    for (input, expected) in [
        ("42:tail", Some((42, "tail"))),
        ("3x:", None),
        (":tail", None),
        ("0:x", Some((0, "x"))),
        ("4294967295:x", Some((4294967295, "x"))),
        ("4294967296:", None),
    ] {
        assert_eq!(number(input), expected, "{input}");
    }
}
