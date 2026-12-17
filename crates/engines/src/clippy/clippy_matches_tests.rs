// codechi:test zut
use super::clippy_matches;

#[test]
fn clippy_matches_matches_records() {
    assert!(clippy_matches("a_b", "error", "a-b"));
    assert!(clippy_matches("a", "warning", "warnings"));
    assert!(!clippy_matches("warnings", "error", "warnings"));
}
