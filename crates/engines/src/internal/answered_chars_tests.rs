// codechi:test zut
use crate::answered_chars::answered_chars;

#[test]
fn answered_chars_records() {
    for (label, records, expected) in [
        ("empty", &[][..], 0),
        ("unicode", &[("é\n", Some(true))], 2),
        ("skip non-answer", &[("a", Some(true)), ("x", Some(false)), ("bc", Some(true))], 3),
        ("stop at unreadable", &[("ab", Some(true)), ("x", None), ("cd", Some(true))], 2),
        ("unreadable first", &[("x", None), ("cd", Some(true))], 0),
    ] {
        assert_eq!(answered_chars(records.iter().copied()), expected, "{label}");
    }
}
