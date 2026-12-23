// codechi:test zut
use super::rule_matches;

#[test]
fn matches_whole_check_all_or_exact_part() {
    for (check, id, expected) in [
        ("ALL", "x", true),
        ("a,b", "b", true),
        ("a,b", "c", false),
        ("ab", "a", false),
        ("", "", true),
        ("a,ALL", "x", false),
    ] {
        assert_eq!(rule_matches(check, id), expected, "check: {check:?}, id: {id:?}");
    }
}
