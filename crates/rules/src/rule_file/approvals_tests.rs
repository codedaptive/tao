// codechi:test zit
//! Unit tests for approvals.rs: two tables are equal only with the same `by`.

use crate::{Approvals, ApprovalsBy};

#[test]
fn tables_differ_by_their_by() {
    assert_ne!(Approvals { by: ApprovalsBy::Author }, Approvals { by: ApprovalsBy::Signature });
}
