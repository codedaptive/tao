// codechi:test zut

use crate::{Approvals, ApprovalsBy};

#[test]
fn tables_differ_by_their_by() {
    assert_ne!(Approvals { by: ApprovalsBy::Author }, Approvals { by: ApprovalsBy::Signature });
}
