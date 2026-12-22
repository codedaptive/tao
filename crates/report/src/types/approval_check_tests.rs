// codechi:test zut
use crate::ApprovalCheck;

#[test]
fn default_is_unchecked_with_no_verdicts() {
    let check = ApprovalCheck::default();
    assert_eq!(check.by, None);
    assert!(!check.checked);
    assert!(check.unverified.is_empty());
}
