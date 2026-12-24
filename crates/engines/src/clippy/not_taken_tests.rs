// codechi:test zut
use super::not_taken;

#[test]
fn not_taken_matches_records() {
    for (code, message, check, expected) in [
        ("E0602", "unknown `a_b`", "a-b", true),
        ("renamed_and_removed_lints", "`old` renamed `new`", "old", true),
        ("E0602", "unknown `other` not `a_b`", "a_b", false),
        ("E0602", "unknown a_b", "a_b", false),
        ("unused_imports", "unused `a_b`", "a_b", false),
    ] {
        assert_eq!(not_taken(code, message, check), expected, "{code}: {message}");
    }
}
