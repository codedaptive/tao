// codechi:test rit
use crate::{test_json::to_json, ApprovalsReport};
use rules::ApprovalsBy;

#[test]
fn serializes_approval_method_and_checked() {
    for (by, checked, expected) in [
        (Some(ApprovalsBy::Author), true, r#"{"by":"author","checked":true}"#),
        (Some(ApprovalsBy::Signature), true, r#"{"by":"signature","checked":true}"#),
        (None, false, r#"{"by":null,"checked":false}"#),
    ] {
        assert_eq!(to_json(&ApprovalsReport { by, checked }), expected, "{by:?}");
    }
}
