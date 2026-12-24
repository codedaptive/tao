// codechi:test zut
use super::is_parse_failure;

#[test]
fn is_parse_failure_matches_records() {
    for (level, code, expected) in [("error", 999, false), ("error", 1000, true), ("error", 1999, true), ("warning", 1000, false), ("error", 2000, false)] {
        assert_eq!(is_parse_failure(level, code), expected, "{level} {code}");
    }
}
