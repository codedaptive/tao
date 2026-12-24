// codechi:test zut
use super::code_of;

#[test]
fn code_of_cases() {
    for (input, expected) in [
        ("unused class 'C'", Some("V102")),
        ("unreachable 'else' block", Some("V201")),
        ("redundant if-condition", Some("V201")),
        ("unsatisfiable 'ternary' condition", Some("V201")),
        ("unsatisfiable 'while' condition", Some("V201")),
        ("unreachable 'else' expression", Some("V201")),
        ("unknown", None),
    ] {
        assert_eq!(code_of(input), expected, "{input}");
    }
}
