// codechi:test zut
use super::finding_of;

#[test]
fn finding_of_cases() {
    for (input, expected) in [
        ("x:y:7: unused class 'C' (90% confidence)", Some(("x:y", 7, "unused class 'C'"))),
        ("x:7: message (xx% confidence)", None),
        ("x:7: message (% confidence)", None),
        ("x:4294967296: message (90% confidence)", None),
    ] {
        assert_eq!(finding_of(input), expected, "{input}");
    }
}
