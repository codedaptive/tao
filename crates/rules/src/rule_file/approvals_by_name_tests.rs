// codechi:test zit
//! Unit tests for approvals_by_name.rs: each way's rule-file word.

use crate::ApprovalsBy;

#[test]
fn each_way_is_named_as_the_rule_file_writes_it() {
    let rows = [(ApprovalsBy::Author, "author"), (ApprovalsBy::Signature, "signature")];
    for (by, name) in rows {
        assert_eq!(by.name(), name, "{by:?}");
    }
}
