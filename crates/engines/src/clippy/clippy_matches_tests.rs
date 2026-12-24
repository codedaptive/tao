// codechi:test zut
use super::clippy_matches;

#[test]
fn clippy_matches_matches_records() {
    for (code, level, check, expected) in [
        ("a_b", "error", "a-b", true),
        ("a_b", "warning", "a-b", true),
        ("a", "warning", "warnings", true),
        ("warnings", "error", "warnings", false),
    ] {
        assert_eq!(clippy_matches(code, level, check), expected, "{code} {level} {check}");
    }
}
