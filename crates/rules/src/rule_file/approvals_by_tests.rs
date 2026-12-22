// codechi:test zut
//! Unit tests for approvals_by.rs: the two ways are told apart.

use crate::ApprovalsBy;

#[test]
fn author_and_signature_differ() {
    assert_ne!(ApprovalsBy::Author, ApprovalsBy::Signature);
}
