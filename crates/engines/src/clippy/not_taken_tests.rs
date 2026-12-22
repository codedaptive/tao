// codechi:test zut
use super::not_taken;

#[test]
fn not_taken_matches_records() {
    assert!(not_taken("E0602", "unknown `a_b`", "a-b"));
    assert!(!not_taken("renamed_and_removed_lints", "`old` renamed `new`", "new"));
}
